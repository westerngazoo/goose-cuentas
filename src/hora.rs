//! La hora a la que se sube un post: «HH:MM», 24 h, en la zona de esta
//! máquina (la del dueño), y el día de la semana de una fecha.
//!
//! Lo puro (validar, el día de la semana) va aparte de leer el reloj, que se
//! pide a `date` como hace `guion_tablero::fecha::hoy`, para que las pruebas
//! no dependan de la hora.

/// «HH:MM» con horas 00–23 y minutos 00–59, dos dígitos cada uno.
pub fn es_hora(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && b[..2].iter().chain(&b[3..]).all(u8::is_ascii_digit)
        && s[..2].parse::<u8>().is_ok_and(|h| h < 24)
        && s[3..].parse::<u8>().is_ok_and(|m| m < 60)
}

/// La hora de ahora en la zona de esta máquina, o `None` si `date` no
/// contesta algo válido (quien llama decide si pedírsela al dueño).
pub fn ahora() -> Option<String> {
    let out = std::process::Command::new("date")
        .arg("+%H:%M")
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && es_hora(&s)).then_some(s)
}

/// La hora que se anota al marcar publicado, sin tocar el reloj: la que dio el
/// dueño (validada) o, si no dio ninguna y la fecha es hoy, `ahora`. Con una
/// fecha que no es hoy y sin hora, `None`: no se anota una hora que no es.
///
/// Errores: la hora dada no es «HH:MM».
pub fn resolver(
    dada: Option<&str>,
    fecha: &str,
    hoy: &str,
    ahora: Option<String>,
) -> Result<Option<String>, String> {
    match dada.map(str::trim).filter(|h| !h.is_empty()) {
        Some(h) if es_hora(h) => Ok(Some(h.to_string())),
        Some(h) => Err(format!("hora «{h}»: HH:MM, 24 h (por ejemplo 13:05)")),
        None => Ok((fecha == hoy).then_some(ahora).flatten()),
    }
}

/// El día de la semana de `fecha` («AAAA-MM-DD»): `lunes` … `domingo`.
/// `None` si no es una fecha de calendario.
pub fn dia_semana(fecha: &str) -> Option<&'static str> {
    if !guion_tablero::fecha::es_fecha(fecha) {
        return None;
    }
    let mut p = fecha.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (p.next()??, p.next()??, p.next()??);
    // días desde 1970-01-01 (H. Hinnant, days_from_civil)
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let dias = era * 146_097 + doe - 719_468;
    // «30 de febrero» no es de calendario: ida y vuelta
    if guion_tablero::fecha::civil(dias) != (y + i64::from(m <= 2), m as u32, d as u32) {
        return None;
    }
    // 1970-01-01 fue jueves
    const NOMBRES: [&str; 7] = [
        "domingo",
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
    ];
    Some(NOMBRES[(dias + 4).rem_euclid(7) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horas_validas_e_invalidas() {
        for ok in ["00:00", "13:00", "09:05", "23:59"] {
            assert!(es_hora(ok), "{ok}");
        }
        for mal in [
            "24:00", "12:60", "9:05", "1300", "12:5", "ab:cd", "12:00:00", "", "12 :00",
        ] {
            assert!(!es_hora(mal), "{mal}");
        }
    }

    #[test]
    fn dias_conocidos() {
        assert_eq!(dia_semana("1970-01-01"), Some("jueves"));
        assert_eq!(dia_semana("2026-12-16"), Some("miércoles"));
        assert_eq!(dia_semana("2024-02-29"), Some("jueves"));
        assert_eq!(dia_semana("2000-03-01"), Some("miércoles"));
        assert_eq!(dia_semana("2026-12-20"), Some("domingo"));
    }

    #[test]
    fn resolver_la_hora_a_anotar() {
        let ya = || Some("13:07".to_string());
        // sin hora y hoy: la del reloj
        assert_eq!(resolver(None, "2026-12-16", "2026-12-16", ya()), Ok(ya()));
        assert_eq!(
            resolver(Some(" "), "2026-12-16", "2026-12-16", ya()),
            Ok(ya())
        );
        // la que da el dueño gana, también en otra fecha
        assert_eq!(
            resolver(Some("00:03"), "2026-12-15", "2026-12-16", ya()),
            Ok(Some("00:03".to_string()))
        );
        // una fecha de otro día sin hora: no se inventa
        assert_eq!(resolver(None, "2026-12-15", "2026-12-16", ya()), Ok(None));
        // el reloj no contestó: sin hora, no error
        assert_eq!(resolver(None, "2026-12-16", "2026-12-16", None), Ok(None));
        // una hora mal escrita se rechaza
        assert!(resolver(Some("25:00"), "2026-12-16", "2026-12-16", ya()).is_err());
    }

    #[test]
    fn dia_de_una_fecha_que_no_existe() {
        assert_eq!(dia_semana("2026-02-30"), None);
        assert_eq!(dia_semana("mañana"), None);
    }
}
