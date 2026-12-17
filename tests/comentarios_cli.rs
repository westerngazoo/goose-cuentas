//! `cuentas comentarios …` end to end: the real binary, a throwaway vault and
//! HOME. The queue never publishes: it only stores, approves and writes the
//! day's batch.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn mundo(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "goose-cuentas-coment-cli-{nombre}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("vault")).unwrap();
    std::fs::create_dir_all(d.join("home")).unwrap();
    let ini = cuentas(&d, &["iniciar"]);
    assert!(ini.status.success(), "{}", texto(&ini));
    std::fs::write(
        d.join("vault/cuentas/cuentas.toml"),
        "version = 1\n[[cuenta]]\nslug = \"fbf\"\nnombre = \"fbf\"\nrepo = \"r\"\n",
    )
    .unwrap();
    d
}

fn cuentas(d: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cuentas"))
        .arg("--vault")
        .arg(d.join("vault"))
        .args(args)
        .env("HOME", d.join("home"))
        .env_remove("GOOSE_VAULT")
        .env_remove("USERPROFILE")
        .output()
        .unwrap()
}

fn texto(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn del_comentario_al_lote_y_a_la_aprobacion() {
    let d = mundo("flujo");
    let o = cuentas(
        &d,
        &[
            "comentarios",
            "agregar",
            "fbf",
            "press-militar",
            "--fecha",
            "2026-12-17",
            "--autor",
            "ana_gym",
            "--texto",
            "¿Y con barra olímpica?",
            "--clase",
            "duda-fisica",
            "--borrador",
            "Con 40 kg, el cálculo del reel; calculado, no medido.",
        ],
    );
    assert!(o.status.success(), "{}", texto(&o));
    assert!(texto(&o).contains("agregado #1"));

    // the same comment again: nothing new
    let o = cuentas(
        &d,
        &[
            "comentarios",
            "agregar",
            "fbf",
            "press-militar",
            "--fecha",
            "2026-12-17",
            "--autor",
            "ana_gym",
            "--texto",
            "¿Y con barra olímpica?",
            "--clase",
            "duda-fisica",
        ],
    );
    assert!(texto(&o).contains("ya estaba #1"), "{}", texto(&o));

    let o = cuentas(&d, &["comentarios", "lote", "fbf", "--fecha", "2026-12-17"]);
    assert!(o.status.success(), "{}", texto(&o));
    let lote =
        std::fs::read_to_string(d.join("vault/cuentas/comentarios/lote-2026-12-17.md")).unwrap();
    assert!(
        lote.contains("## #1 · press-militar · ana_gym · duda-fisica"),
        "{lote}"
    );

    let o = cuentas(
        &d,
        &["comentarios", "marcar", "fbf", "1", "--a", "aprobado"],
    );
    assert!(o.status.success(), "{}", texto(&o));
    let o = cuentas(&d, &["comentarios", "ver", "fbf", "--estado", "aprobado"]);
    assert!(texto(&o).contains("aprobado"), "{}", texto(&o));
}

#[test]
fn un_borrador_de_salud_se_rechaza_y_no_escribe_nada() {
    let d = mundo("salud");
    let o = cuentas(
        &d,
        &[
            "comentarios",
            "agregar",
            "fbf",
            "press-militar",
            "--autor",
            "luis",
            "--texto",
            "Me lesioné el hombro",
            "--clase",
            "salud-lesion",
            "--borrador",
            "Descansa unos días",
        ],
    );
    assert!(!o.status.success());
    assert!(texto(&o).contains("no admite borrador"), "{}", texto(&o));
    assert!(!d.join("vault/cuentas/comentarios/comentarios.csv").exists());
}

#[test]
fn publicado_solo_sale_de_aprobado() {
    let d = mundo("estados");
    cuentas(
        &d,
        &[
            "comentarios",
            "agregar",
            "fbf",
            "press-militar",
            "--autor",
            "ana",
            "--texto",
            "hola",
            "--clase",
            "duda-fisica",
            "--borrador",
            "respuesta",
        ],
    );
    let o = cuentas(
        &d,
        &["comentarios", "marcar", "fbf", "1", "--a", "publicado"],
    );
    assert!(!o.status.success());
    assert!(texto(&o).contains("no se pasa"), "{}", texto(&o));
}
