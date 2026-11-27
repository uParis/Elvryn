//! Arrondis et écriture des nombres, à l'identique de la version web.
//!
//! Un fichier `.dessin` doit sortir octet pour octet comme celui du navigateur :
//! on reproduit donc `toFixed`, `Math.round` et l'écriture des nombres de `JSON.stringify`.

/// `+v.toFixed(d)` : arrondi décimal sur la valeur exacte du flottant,
/// une égalité parfaite s'arrondit vers le plus grand en valeur absolue.
pub fn to_fixed(v: f64, d: usize) -> f64 {
    if !v.is_finite() || v.abs() >= 1e21 {
        return v;
    }
    // 60 décimales suffisent à écrire exactement tout flottant supérieur à 2^-8 ;
    // en dessous, l'arrondi à quelques décimales ne dépend que des premiers chiffres.
    let exact = format!("{:.60}", v.abs());
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(d)).collect();
    if frac.as_bytes().get(d).is_some_and(|&c| c >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let split = digits.len() - d;
    let text = format!(
        "{}{}.{}",
        if v < 0.0 { "-" } else { "" },
        std::str::from_utf8(&digits[..split]).unwrap_or("0"),
        std::str::from_utf8(&digits[split..]).unwrap_or("0"),
    );
    text.parse().unwrap_or(v)
}

/// `Math.round(v)` : l'égalité monte vers +∞ (−2,5 donne −2).
pub fn js_round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 { f + 1.0 } else { f }
}

/// Un nombre écrit comme `JSON.stringify` l'écrit.
pub fn js_number(v: f64) -> String {
    if !v.is_finite() {
        return "null".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    if (1e-6..1e21).contains(&a) {
        // l'écriture la plus courte qui relit le même flottant, sans exposant : comme JavaScript
        return format!("{v}");
    }
    let s = format!("{v:e}");
    match s.split_once('e') {
        Some((m, e)) if !e.starts_with('-') => format!("{m}e+{e}"),
        _ => s,
    }
}

/// `Number(s)` pour une chaîne : espaces ignorés autour, vide = 0, hexadécimal, octal,
/// binaire, `Infinity`, sinon une écriture décimale complète, ou NaN.
pub fn string_to_number(s: &str) -> f64 {
    let t = s.trim_matches(is_js_space);
    if t.is_empty() {
        return 0.0;
    }
    match t {
        "Infinity" | "+Infinity" => return f64::INFINITY,
        "-Infinity" => return f64::NEG_INFINITY,
        _ => {}
    }
    let radix = match t.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => 10,
    };
    if radix != 10 {
        let digits = &t[2..];
        if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
            return f64::NAN;
        }
        return digits.chars().fold(0.0, |n, c| {
            n * radix as f64 + c.to_digit(radix).unwrap_or(0) as f64
        });
    }
    if is_decimal(t) {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// Les espaces que JavaScript retire autour d'un nombre.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// Signe facultatif, chiffres avec ou sans partie décimale (« 1. » et « .5 » comptent),
/// exposant facultatif.
fn is_decimal(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'+' | b'-')));
    let mut digits = 0;
    while b.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
        digits += 1;
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return false;
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(b.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let start = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    i == b.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_become_numbers_like_in_javascript() {
        assert_eq!(string_to_number(" 12 "), 12.0);
        assert_eq!(string_to_number(""), 0.0);
        assert_eq!(string_to_number("\u{a0}\n"), 0.0);
        assert_eq!(string_to_number("1e2"), 100.0);
        assert_eq!(string_to_number(".5"), 0.5);
        assert_eq!(string_to_number("5."), 5.0);
        assert_eq!(string_to_number("-1.5e1"), -15.0);
        assert_eq!(string_to_number("0x10"), 16.0);
        assert_eq!(string_to_number("0b101"), 5.0);
        assert_eq!(string_to_number("-Infinity"), f64::NEG_INFINITY);
        for bad in [
            "x", "1e", "inf", "nan", "1_0", "--1", "-0x10", "0x", "1 2", ".",
        ] {
            assert!(string_to_number(bad).is_nan(), "{bad}");
        }
    }

    #[test]
    fn to_fixed_matches_javascript() {
        assert_eq!(to_fixed(10.46, 1), 10.5);
        assert_eq!(to_fixed(0.25, 1), 0.3); // égalité exacte : vers le haut
        assert_eq!(to_fixed(-1.25, 1), -1.3);
        assert_eq!(to_fixed(1.15, 1), 1.1); // 1,15 vaut en réalité 1,1499999…
        assert_eq!(to_fixed(10.45, 1), 10.4);
        assert_eq!(to_fixed(9.96, 1), 10.0);
        assert_eq!(to_fixed(-0.04, 1), 0.0);
        assert_eq!(to_fixed(1.0005, 3), 1.0); // 1,0005 vaut 1,000499999…
        assert_eq!(to_fixed(0.0625, 3), 0.063);
        assert_eq!(to_fixed(1.23456, 3), 1.235);
    }

    #[test]
    fn js_round_ties_go_up() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(-2.6), -3.0);
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
    }

    #[test]
    fn js_number_matches_json_stringify() {
        assert_eq!(js_number(20.0), "20");
        assert_eq!(js_number(-0.0), "0");
        assert_eq!(js_number(10.5), "10.5");
        assert_eq!(js_number(-3.1), "-3.1");
        assert_eq!(js_number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(1.5e-7), "1.5e-7");
        assert_eq!(js_number(0.000001), "0.000001");
        assert_eq!(js_number(123456789012345680000.0), "123456789012345680000");
        assert_eq!(js_number(f64::NAN), "null");
    }
}
