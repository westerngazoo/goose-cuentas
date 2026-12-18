//! `cuentas` — la línea de comandos de goose-cuentas.

use std::path::Path;

use std::process::ExitCode;

use goose_cuentas::estadisticas::{self, Medicion, Seguidores, Unidad};
use goose_cuentas::registro::Registro;
use goose_cuentas::vault::{inicio, Config, Vault};
use goose_cuentas::{acciones, comentarios, ui};

const USO: &str = "\
cuentas — la administración local de las cuentas de la casa

uso: cuentas [--vault DIR] <comando>

  iniciar [--vault DIR]           crea lo que falte de cuentas/ en el vault (no pisa nada);
                                  con --vault, lo recuerda para la próxima
  tablero [--json]                cada cuenta: estados, seguidores y sus posts con más vistas
  nota                            escribe cuentas/resumen.md en el vault

  stats post <cuenta> <post> [--fecha F] [--vistas N] [--alcance N] [--likes N]
             [--comentarios N] [--guardados N] [--compartidos N] [--seguidores N]
             [--salto N] [--medio S] [--nosegu N]
             [--nota TEXTO]       una medición de un post, copiada de Instagram;
                                  --salto: % que se va antes de 3 s (0 a 100),
                                  --medio: tiempo medio de reproducción en segundos (≥ 0),
                                  --nosegu: % de las vistas de no seguidores (0 a 100)
  stats seguidores <cuenta> <N> [--fecha F] [--nota TEXTO]
  stats ver [<cuenta>] [--json]   las mediciones tal como están en el vault

  comentarios agregar <cuenta> <post> --autor A --texto T --clase C [--borrador B]
              [--nota TEXTO] [--fecha F]   un comentario leído y su borrador (solo duda-fisica
                                  y argumento-equipo admiten borrador; elogio se marca gustado); no repite el mismo
  comentarios ver [<cuenta>] [--estado E] [--json]
  comentarios marcar <cuenta> <1,2,5> --a aprobado|descartado|publicado|gustado
  comentarios lote <cuenta> [--fecha F]   escribe comentarios/lote-F.md con lo nuevo

  pedir <cuenta> <idea…>          pide un reel: un encargo en el repo de la cuenta
        [--formato reel|short|youtube] [--prioridad alta|normal|baja] [--para AAAA-MM-DD]
        [--nivel N] [--variante A --variante B] [--remake <post viejo>] [--notas \"…\"]
  pedidos [<cuenta>]              los encargos y su estado
  publicado <cuenta> <post> [--enlace URL] [--fecha F] [--hora HH:MM]
                                  el dueño lo subió: marca su README; la hora (24 h, de esta
                                  máquina) es la de ahora si la fecha es hoy, o la que des

  ui [--puerto N]                 la interfaz en http://127.0.0.1:7171 (solo en esta máquina)

El vault es --vault, si no $GOOSE_VAULT, si no el que recordó `iniciar`
(~/.config/goose-cuentas/config.toml), si no ~/vaults/personal (o una carpeta con «personal» en ~/vaults).
La fecha por omisión es hoy. <cuenta> es el slug de cuentas/cuentas.toml.
Después de cada medición se reescribe cuentas/resumen.md.";

fn main() -> ExitCode {
    // zsh no trata `#` como comentario en la terminal (interactive_comments
    // viene apagado): lo que va desde un `#` suelto se ignora, como en bash.
    let args: Vec<String> = std::env::args()
        .skip(1)
        .take_while(|a| !a.starts_with('#'))
        .collect();
    match correr(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cuentas: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Los argumentos, separados en posicionales y `--clave valor` / `--bandera`.
struct Args {
    pos: Vec<String>,
    opciones: Vec<(String, Option<String>)>,
}

const BANDERAS: [&str; 2] = ["--json", "--help"];

impl Args {
    fn de(v: Vec<String>) -> Result<Args, String> {
        let mut pos = Vec::new();
        let mut opciones = Vec::new();
        let mut it = v.into_iter();
        while let Some(a) = it.next() {
            if a == "-h" || BANDERAS.contains(&a.as_str()) {
                opciones.push((a, None));
            } else if a.starts_with("--") {
                let v = it.next().ok_or_else(|| format!("{a} necesita un valor"))?;
                opciones.push((a, Some(v)));
            } else {
                pos.push(a);
            }
        }
        Ok(Args { pos, opciones })
    }

    fn tiene(&self, k: &str) -> bool {
        self.opciones.iter().any(|(o, _)| o == k)
    }

    fn valor(&self, k: &str) -> Option<&str> {
        self.opciones
            .iter()
            .rev()
            .find(|(o, _)| o == k)
            .and_then(|(_, v)| v.as_deref())
    }

    fn numero(&self, k: &str) -> Result<Option<u64>, String> {
        self.valor(k)
            .map(|v| {
                v.replace(['_', ',', '\u{202f}', ' '], "")
                    .parse::<u64>()
                    .map_err(|_| format!("{k} «{v}»: un entero ≥ 0"))
            })
            .transpose()
    }

    /// A retention figure (`--salto`, `--medio`, `--nosegu`), validated for
    /// its unit; `None` if the flag was not given.
    fn cifra(&self, k: &str, unidad: Unidad) -> Result<Option<f64>, String> {
        self.valor(k)
            .map(|v| estadisticas::leer_cifra(k, v, unidad).map_err(|e| e.to_string()))
            .transpose()
    }

    /// Falla si hay una opción que el comando no conoce.
    fn solo(&self, permitidas: &[&str]) -> Result<(), String> {
        match self
            .opciones
            .iter()
            .find(|(o, _)| !permitidas.contains(&o.as_str()))
        {
            Some((o, _)) => Err(format!("opción desconocida {o}")),
            None => Ok(()),
        }
    }
}

/// Sin vault conocido: la lista de los que hay y, si hay terminal, la
/// pregunta. Devuelve la ruta elegida.
fn elegir_vault(h: &Path) -> Option<std::path::PathBuf> {
    use std::io::{BufRead, IsTerminal, Write};
    let v = goose_cuentas::vault::descubrir(h);
    if v.is_empty() || !std::io::stdin().is_terminal() {
        return None;
    }
    println!("No sé cuál es tu vault personal. Estos encontré:");
    for (i, p) in v.iter().enumerate() {
        println!("  {}. {}", i + 1, p.display());
    }
    print!(
        "¿Cuál? [1-{}] (o pega una ruta; Enter para salir) ",
        v.len()
    );
    std::io::stdout().flush().ok();
    let mut linea = String::new();
    std::io::stdin().lock().read_line(&mut linea).ok()?;
    let t = linea.trim();
    if t.is_empty() {
        return None;
    }
    match t.parse::<usize>() {
        Ok(n) if (1..=v.len()).contains(&n) => Some(v[n - 1].clone()),
        _ => Some(goose_cuentas::vault::expandir(t, Some(h)).ok()?),
    }
}

fn correr(v: Vec<String>) -> Result<(), String> {
    let a = Args::de(v)?;
    if a.pos.is_empty() || a.tiene("--help") || a.tiene("-h") {
        println!("{USO}");
        return Ok(());
    }
    let casa = inicio();
    let config_ruta = casa.as_deref().map(Config::ruta);
    let config = match &config_ruta {
        Some(r) => Config::leer(r)?,
        None => Config::default(),
    };
    let vault = match Vault::localizar(a.valor("--vault").map(Path::new), &config, casa.as_deref())
    {
        Ok(v) => v,
        // `cuentas iniciar` a secas, sin vault conocido: se elige entre los que hay
        Err(e) if a.pos == ["iniciar"] && a.valor("--vault").is_none() => {
            let h = casa.as_deref().ok_or(e.clone())?;
            let elegido = elegir_vault(h).ok_or(e)?;
            Vault::localizar(Some(&elegido), &config, casa.as_deref())?
        }
        Err(e) => return Err(e),
    };
    // el vault elegido a mano (o `--vault`) se recuerda en el config
    let vault_nombrado =
        a.pos == ["iniciar"] && (a.valor("--vault").is_some() || config.vault.is_none());
    let hoy = guion_tablero::fecha::hoy();
    let fecha = a.valor("--fecha").unwrap_or(&hoy).to_string();
    let pos: Vec<&str> = a.pos.iter().map(String::as_str).collect();

    match pos.as_slice() {
        ["iniciar"] => {
            a.solo(&["--vault"])?;
            let creados = vault.iniciar()?;
            if let (true, Some(r)) = (vault_nombrado, &config_ruta) {
                let v = &vault.raiz;
                let raiz = std::fs::canonicalize(v).map_err(|e| format!("{}: {e}", v.display()))?;
                let nuevo = Config {
                    vault: Some(raiz.display().to_string()),
                    ..config.clone()
                };
                if nuevo != config {
                    nuevo.guardar(r)?;
                    println!("guardado en {}: vault = {}", r.display(), raiz.display());
                }
            }
            if creados.is_empty() {
                println!("{} ya tenía todo", vault.cuentas().display());
            }
            for c in creados {
                println!("creado {}", c.display());
            }
            Ok(())
        }
        ["tablero"] => {
            a.solo(&["--vault", "--json"])?;
            let r = acciones::resumen(&vault, &hoy)?;
            print!(
                "{}",
                if a.tiene("--json") {
                    r.json()
                } else {
                    r.texto()
                }
            );
            Ok(())
        }
        ["nota"] => {
            a.solo(&["--vault"])?;
            println!(
                "escrita {}",
                acciones::escribir_nota(&vault, &hoy)?.display()
            );
            Ok(())
        }
        ["stats", "post", cuenta, post] => {
            a.solo(&[
                "--vault",
                "--fecha",
                "--vistas",
                "--alcance",
                "--likes",
                "--comentarios",
                "--guardados",
                "--compartidos",
                "--seguidores",
                "--salto",
                "--medio",
                "--nosegu",
                "--nota",
            ])?;
            let m = Medicion {
                fecha,
                cuenta: cuenta.to_string(),
                post: post.to_string(),
                vistas: a.numero("--vistas")?,
                alcance: a.numero("--alcance")?,
                likes: a.numero("--likes")?,
                comentarios: a.numero("--comentarios")?,
                guardados: a.numero("--guardados")?,
                compartidos: a.numero("--compartidos")?,
                seguidores_ganados: a.numero("--seguidores")?,
                nota: a.valor("--nota").unwrap_or("").to_string(),
                salto_pct: a.cifra("--salto", Unidad::Porcentaje)?,
                medio_s: a.cifra("--medio", Unidad::Segundos)?,
                no_seguidores_pct: a.cifra("--nosegu", Unidad::Porcentaje)?,
            };
            let nota = acciones::medir_post(&vault, &m, &hoy)?;
            println!("agregada: {} {} del {}", m.cuenta, m.post, m.fecha);
            println!("escrita {}", nota.display());
            Ok(())
        }
        ["stats", "seguidores", cuenta, n] => {
            a.solo(&["--vault", "--fecha", "--nota"])?;
            let seguidores = n
                .replace(['_', ',', '\u{202f}', ' '], "")
                .parse::<u64>()
                .map_err(|_| format!("seguidores «{n}»: un entero ≥ 0"))?;
            let s = Seguidores {
                fecha,
                cuenta: cuenta.to_string(),
                seguidores,
                nota: a.valor("--nota").unwrap_or("").to_string(),
            };
            let nota = acciones::medir_seguidores(&vault, &s, &hoy)?;
            println!(
                "agregada: {} con {} seguidores el {}",
                s.cuenta, s.seguidores, s.fecha
            );
            println!("escrita {}", nota.display());
            Ok(())
        }
        ["stats", "ver", resto @ ..] if resto.len() <= 1 => {
            a.solo(&["--vault", "--json"])?;
            let cuenta = resto.first().copied();
            if let Some(c) = cuenta {
                Registro::leer(&vault.registro())?.cuenta(c)?;
            }
            let es = |c: &str| cuenta.is_none_or(|x| x == c);
            let ms: Vec<Medicion> = estadisticas::leer_posts(&vault.posts_csv())?
                .into_iter()
                .filter(|m| es(&m.cuenta))
                .collect();
            let ss: Vec<Seguidores> = estadisticas::leer_seguidores(&vault.seguidores_csv())?
                .into_iter()
                .filter(|s| es(&s.cuenta))
                .collect();
            if a.tiene("--json") {
                let j = serde_json::json!({ "posts": ms, "seguidores": ss });
                println!(
                    "{}",
                    serde_json::to_string_pretty(&j).map_err(|e| e.to_string())?
                );
            } else {
                for s in &ss {
                    println!("{}  {:<10} seguidores {}", s.fecha, s.cuenta, s.seguidores);
                }
                for m in &ms {
                    let f = |v: Option<u64>| v.map(|x| x.to_string()).unwrap_or_else(|| "—".into());
                    println!(
                        "{}  {:<10} {:<24} vistas {} · likes {} · coment. {} · guard. {} · compart. {} · {}",
                        m.fecha, m.cuenta, m.post, f(m.vistas), f(m.likes), f(m.comentarios),
                        f(m.guardados), f(m.compartidos), m.retencion_texto()
                    );
                }
            }
            Ok(())
        }
        ["comentarios", "agregar", cuenta, post] => {
            a.solo(&[
                "--vault",
                "--fecha",
                "--autor",
                "--texto",
                "--clase",
                "--borrador",
                "--nota",
            ])?;
            let pedido = |k: &str| a.valor(k).ok_or(format!("falta {k}"));
            let n = comentarios::Nuevo {
                fecha,
                cuenta: cuenta.to_string(),
                post: post.to_string(),
                autor: pedido("--autor")?.to_string(),
                texto: pedido("--texto")?.to_string(),
                clase: comentarios::Clase::leer(pedido("--clase")?)?,
                borrador: a.valor("--borrador").unwrap_or("").to_string(),
                nota: a.valor("--nota").unwrap_or("").to_string(),
            };
            let reg = Registro::leer(&vault.registro())?;
            match comentarios::agregar(&vault.comentarios_csv(), &n, &reg)? {
                comentarios::Agregado::Nuevo(id) => println!("agregado #{id}"),
                comentarios::Agregado::Repetido(id) => println!("ya estaba #{id}"),
            }
            Ok(())
        }
        ["comentarios", "ver", resto @ ..] if resto.len() <= 1 => {
            a.solo(&["--vault", "--estado", "--json"])?;
            let estado = a
                .valor("--estado")
                .map(comentarios::Estado::leer)
                .transpose()?;
            let cuenta = resto.first().copied();
            if let Some(c) = cuenta {
                Registro::leer(&vault.registro())?.cuenta(c)?;
            }
            let cola: Vec<_> = comentarios::leer(&vault.comentarios_csv())?
                .into_iter()
                .filter(|c| cuenta.is_none_or(|x| x == c.cuenta))
                .filter(|c| estado.is_none_or(|e| e == c.estado))
                .collect();
            if a.tiene("--json") {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&cola).map_err(|e| e.to_string())?
                );
            } else {
                for c in &cola {
                    println!(
                        "#{:<3} {}  {:<8} {:<20} {:<10} {:<22} {}",
                        c.id,
                        c.fecha,
                        c.cuenta,
                        c.post,
                        c.estado.nombre(),
                        c.clase.nombre(),
                        c.texto
                    );
                }
            }
            Ok(())
        }
        ["comentarios", "marcar", cuenta, ids] => {
            a.solo(&["--vault", "--a"])?;
            Registro::leer(&vault.registro())?.cuenta(cuenta)?;
            let a_estado = comentarios::Estado::leer(a.valor("--a").ok_or("falta --a")?)?;
            let ids = comentarios::leer_ids(ids)?;
            comentarios::marcar(&vault.comentarios_csv(), cuenta, &ids, a_estado)?;
            println!("{} comentario(s) → {}", ids.len(), a_estado.nombre());
            Ok(())
        }
        ["comentarios", "lote", cuenta] => {
            a.solo(&["--vault", "--fecha"])?;
            Registro::leer(&vault.registro())?.cuenta(cuenta)?;
            let cola = comentarios::leer(&vault.comentarios_csv())?;
            let ruta = vault.lote_md(&fecha);
            if let Some(dir) = ruta.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&ruta, comentarios::lote_md(&cola, cuenta, &fecha))
                .map_err(|e| format!("{}: {e}", ruta.display()))?;
            println!("escrita {}", ruta.display());
            Ok(())
        }
        ["pedir", cuenta, idea @ ..] if !idea.is_empty() => {
            a.solo(&[
                "--vault",
                "--formato",
                "--prioridad",
                "--para",
                "--nivel",
                "--variante",
                "--remake",
                "--notas",
            ])?;
            let d = guion_tablero::encargos::Detalles {
                formato: a.valor("--formato").map(str::to_string),
                prioridad: a.valor("--prioridad").map(str::to_string),
                para: a.valor("--para").map(str::to_string),
                nivel: a.valor("--nivel").map(str::to_string),
                variantes: a
                    .opciones
                    .iter()
                    .filter(|(o, _)| o == "--variante")
                    .filter_map(|(_, v)| v.clone())
                    .collect(),
                remake: a.valor("--remake").map(str::to_string),
                notas: a.valor("--notas").map(str::to_string),
                post: None,
            };
            let (e, repo) = acciones::pedir(&vault, cuenta, &idea.join(" "), &hoy, &d)?;
            println!(
                "{} para {}: «{}» (en {}/encargos.toml)",
                e.id,
                e.cuenta,
                e.idea,
                repo.display()
            );
            Ok(())
        }
        ["pedidos", resto @ ..] if resto.len() <= 1 => {
            a.solo(&["--vault"])?;
            if let Some(s) = resto.first() {
                Registro::leer(&vault.registro())?.cuenta(s)?;
            }
            for c in acciones::cuentas(&vault)?
                .iter()
                .filter(|c| resto.first().is_none_or(|s| *s == c.slug))
            {
                for p in &c.pedidos {
                    let e = &p.encargo;
                    let post = p
                        .post_ruta
                        .as_deref()
                        .or(e.post.as_deref())
                        .map(|r| format!(" → {r}"))
                        .unwrap_or_default();
                    println!(
                        "{} {}  {:<10} {:<10} {}{post}",
                        e.id, e.fecha, c.slug, p.vivo, e.idea
                    );
                }
            }
            Ok(())
        }
        ["publicado", cuenta, post] => {
            a.solo(&["--vault", "--fecha", "--enlace", "--hora"])?;
            let hora = goose_cuentas::hora::resolver(
                a.valor("--hora"),
                &fecha,
                &hoy,
                goose_cuentas::hora::ahora(),
            )?;
            let (readme, linea, repo) = acciones::marcar_publicado(
                &vault,
                cuenta,
                post,
                &fecha,
                a.valor("--enlace"),
                hora.as_deref(),
            )?;
            println!("{readme}\n{linea}");
            println!("(falta el commit en {})", repo.display());
            Ok(())
        }
        ["ui"] => {
            a.solo(&["--vault", "--puerto"])?;
            let puerto = match a.valor("--puerto") {
                Some(p) => p.parse::<u16>().map_err(|_| format!("--puerto «{p}»"))?,
                None => ui::PUERTO,
            };
            Registro::leer(&vault.registro())?;
            ui::servir(&vault, puerto)
        }
        _ => Err(format!("no entiendo «{}»; cuentas --help", a.pos.join(" "))),
    }
}
