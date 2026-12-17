//! `publicar/ORDEN.md`: el orden en que se suben los reels de cada cuenta.
//!
//! El archivo lo escriben los agentes de las cuentas; aquí se lee tal cual y
//! solo se reescribe la línea de estado de una entrada. Su forma:
//!
//! ```text
//! ## @cuenta                      ← una sección por cuenta
//! (texto: notas de la sección)
//! ### 1. Título                   ← o ####; el número es opcional
//! - **Carpeta:** `publicar/…/tema/`
//! **Caption** … ```text … ```
//! <summary>Texto alternativo …</summary> ```text … ```
//! - [ ] Publicado · fecha: ______ · enlace: ______
//! ```
//!
//! Una entrada es un encabezado seguido de su `**Carpeta:**`; los encabezados
//! sin carpeta («Diseño nuevo…», «Después…») solo agrupan. Una entrada acaba
//! en el siguiente encabezado o `---`; si no trae su línea `Publicado`, marcarla
//! la agrega al final de la entrada.

use serde::Serialize;

/// Una entrada: un reel por subir (o ya subido).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entrada {
    pub titulo: String,
    /// La carpeta del paquete, relativa a la raíz del repo, sin `/` final.
    pub carpeta: String,
    pub publicado: bool,
    pub fecha: Option<String>,
    /// «HH:MM», si la línea de estado trae `hora:` (las anteriores no).
    pub hora: Option<String>,
    pub enlace: Option<String>,
    /// El caption y el texto alternativo tal como vienen en ORDEN.md.
    pub caption: Option<String>,
    pub alt: Option<String>,
    /// El índice de la línea `- [ ] Publicado …` (para reescribirla).
    #[serde(skip)]
    pub linea_estado: Option<usize>,
    /// El índice de la última línea no vacía de la entrada (para agregar la
    /// línea de estado si falta).
    #[serde(skip)]
    pub linea_fin: usize,
}

/// Una sección (una cuenta).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Seccion {
    pub titulo: String,
    /// El texto antes de la primera entrada (avisos, «primero el perfil»…).
    pub nota: String,
    pub entradas: Vec<Entrada>,
}

fn quitar_numero(t: &str) -> String {
    let t = t.trim();
    let sin = t.trim_start_matches(|c: char| c.is_ascii_digit());
    match sin.strip_prefix(". ") {
        Some(r) if sin.len() < t.len() => r.trim().to_string(),
        _ => t.to_string(),
    }
}

fn entre_comillas(linea: &str) -> Option<String> {
    let a = linea.find('`')?;
    let b = linea[a + 1..].find('`')?;
    Some(linea[a + 1..a + 1 + b].trim_end_matches('/').to_string())
}

/// `fecha: X · hora: H · enlace: Y` de la línea de estado (`hora:` es
/// opcional); los huecos (`______`, vacío, `(pendiente)`) son `None`.
#[allow(clippy::type_complexity)]
fn estado(linea: &str) -> (bool, Option<String>, Option<String>, Option<String>) {
    let publicado = linea.contains("[x]") || linea.contains("[X]");
    let campo = |k: &str| {
        let i = linea.find(k)? + k.len();
        let resto = &linea[i..];
        let fin = resto.find('·').unwrap_or(resto.len());
        let v = resto[..fin].trim();
        (!v.is_empty() && !v.chars().all(|c| c == '_') && v != "(pendiente)").then(|| v.to_string())
    };
    (publicado, campo("fecha:"), campo("hora:"), campo("enlace:"))
}

fn es_estado(linea: &str) -> bool {
    let t = linea.trim_start();
    (t.starts_with("- [ ]") || t.starts_with("- [x]") || t.starts_with("- [X]"))
        && t.contains("Publicado")
}

/// Lee el texto de ORDEN.md.
pub fn parse(texto: &str) -> Vec<Seccion> {
    let lineas: Vec<&str> = texto.lines().collect();
    let mut secciones: Vec<Seccion> = Vec::new();
    let mut encabezado: Option<String> = None;
    let mut i = 0;
    // a qué bloque ```text va lo que sigue: el caption o el alt
    let mut siguiente_bloque: Option<bool> = None; // Some(true) = caption, Some(false) = alt
                                                   // si las líneas que siguen todavía son de la última entrada
    let mut abierta = false;
    while i < lineas.len() {
        let l = lineas[i];
        if l.starts_with("## ")
            || l.starts_with("### ")
            || l.starts_with("#### ")
            || l.trim() == "---"
        {
            abierta = false;
        }
        if let Some(t) = l.strip_prefix("## ") {
            secciones.push(Seccion {
                titulo: t.trim().to_string(),
                nota: String::new(),
                entradas: Vec::new(),
            });
            encabezado = None;
            siguiente_bloque = None;
        } else if let Some(t) = l.strip_prefix("#### ").or_else(|| l.strip_prefix("### ")) {
            encabezado = Some(quitar_numero(t));
            siguiente_bloque = None;
        } else if let Some(s) = secciones.last_mut() {
            if l.contains("**Carpeta:**") {
                if let (Some(t), Some(c)) = (encabezado.take(), entre_comillas(l)) {
                    s.entradas.push(Entrada {
                        titulo: t,
                        carpeta: c,
                        publicado: false,
                        fecha: None,
                        hora: None,
                        enlace: None,
                        caption: None,
                        alt: None,
                        linea_estado: None,
                        linea_fin: i,
                    });
                    abierta = true;
                }
            } else if l.starts_with("**Caption**") {
                siguiente_bloque = Some(true);
            } else if l.contains("<summary>") && l.contains("Texto alternativo") {
                siguiente_bloque = Some(false);
            } else if l.trim_start().starts_with("```text") {
                let mut bloque = Vec::new();
                i += 1;
                while i < lineas.len() && !lineas[i].trim_start().starts_with("```") {
                    bloque.push(lineas[i]);
                    i += 1;
                }
                let texto = bloque.join("\n").trim().to_string();
                if let (Some(es_caption), Some(e)) =
                    (siguiente_bloque.take(), s.entradas.last_mut())
                {
                    if e.linea_estado.is_none() {
                        if es_caption {
                            e.caption = Some(texto);
                        } else {
                            e.alt = Some(texto);
                        }
                    }
                }
            } else if es_estado(l) {
                if let Some(e) = s.entradas.last_mut() {
                    if e.linea_estado.is_none() {
                        let (p, f, h, en) = estado(l);
                        e.publicado = p;
                        e.fecha = f;
                        e.hora = h;
                        e.enlace = en;
                        e.linea_estado = Some(i);
                    }
                }
            } else if s.entradas.is_empty()
                && encabezado.is_none()
                && l.trim() != "---"
                && (!s.nota.is_empty() || !l.trim().is_empty())
            {
                s.nota.push_str(l);
                s.nota.push('\n');
            }
        }
        // `i` is the closing ``` of a code block when one was just read
        if abierta && !l.trim().is_empty() {
            if let Some(e) = secciones.last_mut().and_then(|s| s.entradas.last_mut()) {
                e.linea_fin = i.min(lineas.len() - 1);
            }
        }
        i += 1;
    }
    for s in &mut secciones {
        s.nota = s.nota.trim().to_string();
    }
    secciones
}

/// Si `texto` tiene una entrada con `carpeta` (con o sin `/` al final).
pub fn tiene(texto: &str, carpeta: &str) -> bool {
    let carpeta = carpeta.trim_end_matches('/');
    parse(texto)
        .into_iter()
        .flat_map(|s| s.entradas)
        .any(|e| e.carpeta == carpeta)
}

/// El texto con la entrada de `carpeta` marcada publicada en `fecha` (y a la
/// `hora`, «HH:MM», si se da), con su enlace si lo hay. Si ya estaba
/// publicada, solo completa el enlace y conserva su fecha y su hora. Si la
/// entrada no tiene línea `Publicado`, se agrega (tras una línea en blanco)
/// después de su última línea; el resto del texto no cambia.
///
/// Errores: la carpeta no está en el texto, o la entrada ya está publicada y
/// no hay enlace nuevo que completar.
pub fn marcar(
    texto: &str,
    carpeta: &str,
    fecha: &str,
    enlace: Option<&str>,
    hora: Option<&str>,
) -> Result<String, String> {
    let carpeta = carpeta.trim_end_matches('/');
    let e = parse(texto)
        .into_iter()
        .flat_map(|s| s.entradas)
        .find(|e| e.carpeta == carpeta)
        .ok_or_else(|| format!("ORDEN.md no tiene la carpeta «{carpeta}»"))?;
    if e.publicado && (enlace.is_none() || e.enlace.is_some()) {
        return Err(format!("«{}» ya está marcado publicado", e.titulo));
    }
    let fecha = if e.publicado {
        e.fecha.clone().unwrap_or_else(|| fecha.to_string())
    } else {
        fecha.to_string()
    };
    let hora = if e.publicado {
        e.hora.clone().or_else(|| hora.map(str::to_string))
    } else {
        hora.map(str::to_string)
    };
    let hora = hora.map(|h| format!(" · hora: {h}")).unwrap_or_default();
    let enlace = enlace.unwrap_or("(pendiente)");
    let lineas: Vec<&str> = texto.split_inclusive('\n').collect();
    let mut out = String::with_capacity(texto.len() + 64);
    match e.linea_estado {
        Some(n) => {
            let vieja = lineas[n];
            let sangria = &vieja[..vieja.len() - vieja.trim_start().len()];
            let fin = &vieja[vieja.trim_end_matches(['\n', '\r']).len()..];
            let nueva =
                format!("{sangria}- [x] Publicado · fecha: {fecha}{hora} · enlace: {enlace}{fin}");
            for (i, l) in lineas.iter().enumerate() {
                out.push_str(if i == n { &nueva } else { l });
            }
        }
        None => {
            for (i, l) in lineas.iter().enumerate() {
                out.push_str(l);
                if i == e.linea_fin {
                    if !l.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str(&format!(
                        "\n- [x] Publicado · fecha: {fecha}{hora} · enlace: {enlace}\n"
                    ));
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORDEN: &str = "# Orden

Texto general.

---

## @rotorfisicoracing

Ya publicados: varios.

### 1. ¿Por qué frena? (nivel 1)

- **Carpeta:** `publicar/rotor/nivel-1/frenar/`
- **Video:** `frenar.mp4`

**Caption** (pégalo tal cual):

```text
¿Por qué frena?

#f1 #karting
```

<details><summary>Texto alternativo (Configuración avanzada → Accesibilidad)</summary>

```text
Un kart frena.
```

</details>

- [x] Publicado · fecha: 2026-10-19 · enlace: (pendiente)

### 2. La rueda

- **Carpeta:** `publicar/rotor/nivel-1/rueda/`

- [ ] Publicado · fecha: ______ · enlace: ______

### Después (todavía no se sube)

Nada.

## Physicus Mathematicus Magiae Obscurae

> **Alto:** no subas lo viejo.

### Diseño nuevo

#### El intro (primero)

- **Carpeta:** `publicar/pmmo/intro/`

- [ ] Publicado · fecha: · enlace:
";

    #[test]
    fn lee_secciones_entradas_y_estado() {
        let s = parse(ORDEN);
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].titulo, "@rotorfisicoracing");
        assert_eq!(s[0].nota, "Ya publicados: varios.");
        assert_eq!(s[0].entradas.len(), 2);
        let e = &s[0].entradas[0];
        assert_eq!(e.titulo, "¿Por qué frena? (nivel 1)");
        assert_eq!(e.carpeta, "publicar/rotor/nivel-1/frenar");
        assert!(e.publicado);
        assert_eq!(e.fecha.as_deref(), Some("2026-10-19"));
        assert_eq!(e.enlace, None);
        assert_eq!(
            e.caption.as_deref(),
            Some("¿Por qué frena?\n\n#f1 #karting")
        );
        assert_eq!(e.alt.as_deref(), Some("Un kart frena."));
        assert!(!s[0].entradas[1].publicado);
        assert_eq!(s[0].entradas[1].fecha, None);
        assert_eq!(s[1].entradas[0].titulo, "El intro (primero)");
        assert!(s[1].nota.contains("Alto"));
    }

    #[test]
    fn marca_y_completa_el_enlace() {
        let t = marcar(
            ORDEN,
            "publicar/rotor/nivel-1/rueda/",
            "2026-10-21",
            None,
            None,
        )
        .unwrap();
        assert!(
            t.contains("- [x] Publicado · fecha: 2026-10-21 · enlace: (pendiente)\n\n### Después")
        );
        let e = &parse(&t)[0].entradas[1];
        assert!(e.publicado);
        let u = marcar(
            &t,
            "publicar/rotor/nivel-1/rueda",
            "2026-10-22",
            Some("https://www.instagram.com/reel/x/"),
            None,
        )
        .unwrap();
        let e = &parse(&u)[0].entradas[1];
        assert_eq!(e.fecha.as_deref(), Some("2026-10-21"));
        assert_eq!(
            e.enlace.as_deref(),
            Some("https://www.instagram.com/reel/x/")
        );
        assert!(
            marcar(&u, "publicar/rotor/nivel-1/rueda", "2026-10-22", None, None)
                .unwrap_err()
                .contains("ya está")
        );
        assert!(marcar(ORDEN, "publicar/x", "2026-10-22", None, None)
            .unwrap_err()
            .contains("no tiene la carpeta"));
        // el resto del archivo no cambia
        assert_eq!(u.lines().count(), ORDEN.lines().count());
    }

    /// An entry written without its `- [ ] Publicado` line (fbf's biceps reel,
    /// 2026-12-04) could not be marked: «Ya lo subí» answered «no tiene línea
    /// «Publicado»». Marking it adds the line at the end of the entry.
    const SIN_ESTADO: &str = "## @fisicobuenfisico

La cola se vació.

### 1. Curl de bíceps (formato HUD)

- **Carpeta:** `publicar/fbf/biceps-guia/`

**Caption** (pégalo tal cual):

```text
¿Abajo o a la mitad?

---
#biceps
```

---

## @otra

### 1. Otro

- **Carpeta:** `publicar/otra/otro/`

- [ ] Publicado · fecha: ______ · enlace: ______
";

    #[test]
    fn marca_una_entrada_sin_linea_de_estado() {
        let t = marcar(
            SIN_ESTADO,
            "publicar/fbf/biceps-guia",
            "2026-12-04",
            None,
            None,
        )
        .unwrap();
        assert!(t.contains(
            "#biceps\n```\n\n- [x] Publicado · fecha: 2026-12-04 · enlace: (pendiente)\n\n---\n\n## @otra"
        ));
        let s = parse(&t);
        let e = &s[0].entradas[0];
        assert!(e.publicado);
        assert_eq!(e.fecha.as_deref(), Some("2026-12-04"));
        // the caption (with its own `---`) is untouched, and so is the next section
        assert_eq!(
            e.caption.as_deref(),
            Some("¿Abajo o a la mitad?\n\n---\n#biceps")
        );
        assert!(!s[1].entradas[0].publicado);
        assert_eq!(t.lines().count(), SIN_ESTADO.lines().count() + 2);
        // the added line is a normal one: the link can be completed later
        let u = marcar(
            &t,
            "publicar/fbf/biceps-guia",
            "2026-12-05",
            Some("https://www.instagram.com/reel/y/"),
            None,
        )
        .unwrap();
        let e = &parse(&u)[0].entradas[0];
        assert_eq!(e.fecha.as_deref(), Some("2026-12-04"));
        assert_eq!(
            e.enlace.as_deref(),
            Some("https://www.instagram.com/reel/y/")
        );
    }

    #[test]
    fn marca_la_ultima_entrada_sin_estado_ni_salto_final() {
        let texto = "## @a\n\n### 1. Uno\n\n- **Carpeta:** `publicar/a/uno/`";
        let t = marcar(texto, "publicar/a/uno", "2026-12-04", None, None).unwrap();
        assert_eq!(
            t,
            "## @a\n\n### 1. Uno\n\n- **Carpeta:** `publicar/a/uno/`\n\n- [x] Publicado · fecha: 2026-12-04 · enlace: (pendiente)\n"
        );
        assert!(parse(&t)[0].entradas[0].publicado);
    }

    #[test]
    fn la_hora_se_escribe_y_se_lee() {
        let t = marcar(
            ORDEN,
            "publicar/rotor/nivel-1/rueda",
            "2026-12-16",
            None,
            Some("14:05"),
        )
        .unwrap();
        assert!(
            t.contains("- [x] Publicado · fecha: 2026-12-16 · hora: 14:05 · enlace: (pendiente)\n")
        );
        let e = &parse(&t)[0].entradas[1];
        assert_eq!(e.fecha.as_deref(), Some("2026-12-16"));
        assert_eq!(e.hora.as_deref(), Some("14:05"));
        assert_eq!(e.enlace, None);
        assert_eq!(t.lines().count(), ORDEN.lines().count());
    }

    #[test]
    fn completar_el_enlace_conserva_la_hora_de_la_primera_vez() {
        let t = marcar(
            ORDEN,
            "publicar/rotor/nivel-1/rueda",
            "2026-12-16",
            None,
            Some("14:05"),
        )
        .unwrap();
        let u = marcar(
            &t,
            "publicar/rotor/nivel-1/rueda",
            "2026-12-17",
            Some("https://www.instagram.com/reel/x/"),
            Some("09:00"),
        )
        .unwrap();
        let e = &parse(&u)[0].entradas[1];
        assert_eq!(e.fecha.as_deref(), Some("2026-12-16"));
        assert_eq!(e.hora.as_deref(), Some("14:05"));
        assert_eq!(
            e.enlace.as_deref(),
            Some("https://www.instagram.com/reel/x/")
        );
    }

    #[test]
    fn una_entrada_vieja_sin_hora_sigue_leyendose_y_recibe_la_que_llega_con_el_enlace() {
        // `frenar` ya estaba publicada (2026-10-19, enlace pendiente) y sin hora
        let e = &parse(ORDEN)[0].entradas[0];
        assert!(e.publicado);
        assert_eq!(e.hora, None);
        let u = marcar(
            ORDEN,
            "publicar/rotor/nivel-1/frenar",
            "2026-12-17",
            Some("https://www.instagram.com/reel/z/"),
            Some("13:00"),
        )
        .unwrap();
        let e = &parse(&u)[0].entradas[0];
        assert_eq!(e.fecha.as_deref(), Some("2026-10-19"));
        assert_eq!(e.hora.as_deref(), Some("13:00"));
    }
}
