//! Colors, as CSS writes them, and their other forms: "#1c1b19", "rgb(28, 27, 25) to hsl",
//! "hsl(40, 6%, 10%)", "oklch(22.29% 0.0037 84.59)".

use crate::calc::{asked, Answer};

/// A color as screens have it: red, green, blue and how solid it is, 0 to 255 each.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Color([u8; 4]);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    Hex,
    Rgb,
    Hsl,
    Oklch,
}

const FORMS: [(Form, &str); 4] = [(Form::Hex, "Hex"), (Form::Rgb, "RGB"), (Form::Hsl, "HSL"), (Form::Oklch, "OKLCH")];

fn form(name: &str) -> Option<Form> {
    Some(match name.to_ascii_lowercase().as_str() {
        "hex" => Form::Hex,
        "rgb" | "rgba" => Form::Rgb,
        "hsl" | "hsla" => Form::Hsl,
        "oklch" => Form::Oklch,
        _ => return None,
    })
}

/// The color in the form asked for ("#1c1b19 to hsl"), or else RGB for a hex one and hex for the
/// rest, with its other forms under it.
pub fn answer(text: &str) -> Option<Answer> {
    let (color, typed, to) = match asked(text) {
        Some((from, to)) => {
            let (color, typed) = parse(from)?;
            (color, typed, form(to)?)
        }
        None => {
            let (color, typed) = parse(text)?;
            (color, typed, if typed == Form::Hex { Form::Rgb } else { Form::Hex })
        }
    };
    let others: Vec<String> = FORMS.iter().filter(|(f, _)| *f != to && *f != typed).map(|(f, _)| write(color, *f)).collect();
    Some(Answer { value: write(color, to), detail: others.join(" · "), color: Some(write(color, Form::Hex)) })
}

/// Every form of a color, by name, for the preview.
pub fn forms(text: &str) -> Option<Vec<(&'static str, String)>> {
    let (color, _) = parse(text)?;
    Some(FORMS.iter().map(|(f, name)| (*name, write(color, *f))).collect())
}

/// A hex color needs its #, so words ("facade") and plain numbers aren't taken for one, and 3, 6 or
/// 8 digits: CSS has 4 too, but "#2041" is far more often a ticket. As with a sum, a missing last
/// bracket is forgiven while typing.
fn parse(text: &str) -> Option<(Color, Form)> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix('#') {
        let d: Vec<u8> = hex.chars().map(|c| c.to_digit(16).map(|d| d as u8)).collect::<Option<_>>()?;
        let two = |i: usize| d[i] * 16 + d[i + 1];
        let color = match d.len() {
            3 => [d[0] * 17, d[1] * 17, d[2] * 17, 255],
            6 => [two(0), two(2), two(4), 255],
            8 => [two(0), two(2), two(4), two(6)],
            _ => return None,
        };
        return Some((Color(color), Form::Hex));
    }
    let (name, rest) = text.split_once('(')?;
    let form = form(name.trim()).filter(|f| *f != Form::Hex)?;
    // Both ways CSS has of writing them: "28, 27, 25, 0.5" and "28 27 25 / 50%".
    let rest = rest.strip_suffix(')').unwrap_or(rest).replace([',', '/'], " ");
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if !(3..=4).contains(&parts.len()) {
        return None;
    }
    let hue = || number(parts[2 * usize::from(form == Form::Oklch)].trim_end_matches("deg").trim_end_matches('°')).map(|h| h.rem_euclid(360.0));
    let [r, g, b] = match form {
        Form::Rgb => [part(parts[0], 255.0)?, part(parts[1], 255.0)?, part(parts[2], 255.0)?],
        Form::Hsl => {
            let percent = |p: &str| part(p.trim_end_matches('%'), 100.0);
            from_hsl(hue()?, percent(parts[1])?, percent(parts[2])?)
        }
        _ => from_oklch(part(parts[0], 1.0)?, part(parts[1], 0.4)? * 0.4, hue()?)?,
    };
    let alpha = parts.get(3).map_or(Some(1.0), |a| part(a, 1.0))?;
    Some((Color([r, g, b, alpha].map(|v| (v * 255.0).round() as u8)), form))
}

fn number(text: &str) -> Option<f64> {
    text.parse().ok().filter(|v: &f64| v.is_finite())
}

/// How much of `most` it is, 0 to 1, whether it's written as a number or as a percentage.
fn part(text: &str, most: f64) -> Option<f64> {
    let v = match text.strip_suffix('%') {
        Some(p) => number(p)? / 100.0,
        None => number(text)? / most,
    };
    (0.0..=1.0).contains(&v).then_some(v)
}

/// Written precisely enough to come back as the same color.
fn write(Color(c): Color, form: Form) -> String {
    let [r, g, b, a] = c;
    let solid = a == 255;
    // Two decimals if they're enough, as browsers write it.
    let alpha = || {
        let v = f64::from(a) / 255.0;
        let two = (v * 100.0).round() / 100.0;
        short(if (two * 255.0).round() as u8 == a { two } else { v }, 3)
    };
    let rgb = [r, g, b].map(|v| f64::from(v) / 255.0);
    match form {
        Form::Hex if solid => format!("#{r:02x}{g:02x}{b:02x}"),
        Form::Hex => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
        Form::Rgb if solid => format!("rgb({r}, {g}, {b})"),
        Form::Rgb => format!("rgba({r}, {g}, {b}, {})", alpha()),
        Form::Hsl => {
            let (h, s, l) = to_hsl(rgb);
            let hsl = format!("{}, {}%, {}%", short(h, 1), short(s * 100.0, 1), short(l * 100.0, 1));
            if solid { format!("hsl({hsl})") } else { format!("hsla({hsl}, {})", alpha()) }
        }
        Form::Oklch => {
            let (l, c, h) = to_oklch(rgb);
            let lch = format!("{}% {} {}", short(l * 100.0, 2), short(c, 5), short(h, 2));
            if solid { format!("oklch({lch})") } else { format!("oklch({lch} / {})", alpha()) }
        }
    }
}

/// With this many decimals at most, and no trailing zeros.
fn short(v: f64, decimals: usize) -> String {
    let s = format!("{v:.decimals$}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn to_hsl([r, g, b]: [f64; 3]) -> (f64, f64, f64) {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let (l, d) = ((max + min) / 2.0, max - min);
    if d == 0.0 {
        return (0.0, 0.0, l);
    }
    let sixth = if max == r {
        (g - b) / d
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    ((sixth * 60.0).rem_euclid(360.0), d / (1.0 - (2.0 * l - 1.0).abs()), l)
}

fn from_hsl(h: f64, s: f64, l: f64) -> [f64; 3] {
    [0.0, 8.0, 4.0].map(|n| {
        let k = (n + h / 30.0) % 12.0;
        l - s * l.min(1.0 - l) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    })
}

// OKLCH, with the numbers from https://bottosson.github.io/posts/oklab/.

fn to_oklch(rgb: [f64; 3]) -> (f64, f64, f64) {
    let [r, g, b] = rgb.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    let light = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
    let x = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
    let y = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;
    let chroma = x.hypot(y);
    // A gray has no hue, only what rounding leaves of one.
    if chroma < 0.0001 { (light, 0.0, 0.0) } else { (light, chroma, y.atan2(x).to_degrees().rem_euclid(360.0)) }
}

/// None for the colors OKLCH has and the other forms don't.
fn from_oklch(light: f64, chroma: f64, hue: f64) -> Option<[f64; 3]> {
    let (y, x) = hue.to_radians().sin_cos();
    let (x, y) = (x * chroma, y * chroma);
    let l = (light + 0.3963377774 * x + 0.2158037573 * y).powi(3);
    let m = (light - 0.1055613458 * x - 0.0638541728 * y).powi(3);
    let s = (light - 0.0894841775 * x - 1.2914855480 * y).powi(3);
    let rgb = [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
    .map(|v| if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 });
    let close = 0.5 / 255.0;
    rgb.iter().all(|v| (-close..=1.0 + close).contains(v)).then(|| rgb.map(|v| v.clamp(0.0, 1.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        let c = |s: &str| answer(s).map(|a| a.value);
        assert_eq!(c("#1c1b19").as_deref(), Some("rgb(28, 27, 25)"));
        assert_eq!(c("#FFF").as_deref(), Some("rgb(255, 255, 255)"));
        assert_eq!(c("rgb(28, 27, 25)").as_deref(), Some("#1c1b19"));
        assert_eq!(c("rgb(28 27 25").as_deref(), Some("#1c1b19"));
        assert_eq!(c("hsl(210, 50%, 40%)").as_deref(), Some("#336699"));
        assert_eq!(c("hsl(-150deg 50% 40%)").as_deref(), Some("#336699"));
        assert_eq!(c("#1c1b19 to hsl").as_deref(), Some("hsl(40, 5.7%, 10.4%)"));
        assert_eq!(c("RGB(255, 0, 0) in OKLCH").as_deref(), Some("oklch(62.8% 0.25768 29.23)"));
        assert_eq!(c("#fff as oklch").as_deref(), Some("oklch(100% 0 0)"));
        assert_eq!(c("#fff to hex").as_deref(), Some("#ffffff"));
        // See-through ones.
        assert_eq!(c("#33669980").as_deref(), Some("rgba(51, 102, 153, 0.5)"));
        assert_eq!(c("rgb(51 102 153 / 50%)").as_deref(), Some("#33669980"));
        let a = answer("#336699").unwrap();
        assert_eq!((a.detail.as_str(), a.color.as_deref()), ("hsl(210, 50%, 40%) · oklch(49.93% 0.09866 250.43)", Some("#336699")));
    }

    #[test]
    fn not_colors() {
        for s in [
            "fff", "facade", "123456", "#", "#1", "#12", "#2041", "#12345", "#hello", "#1c1b19 notes", "c#", "rgb", "rgb(", "rgb(1, 2)",
            "rgb(300, 0, 0)", "rgb(nan, 0, 0)", "hsl(inf, 0, 0)", "rgb(1, 2, 3) mixer", "oklch(70% 0.4 150)", "#fff to km", "#fff to", "hex to rgb", "log(2)", "#ééé",
        ] {
            assert_eq!(answer(s), None, "{s} isn't a color");
        }
    }

    #[test]
    fn every_form_is_the_same_color() {
        for n in (0..=0xff_ffff_u32).step_by(997) {
            let [_, r, g, b] = n.to_be_bytes();
            let color = Color([r, g, b, (n % 256) as u8]);
            for (form, _) in FORMS {
                let text = write(color, form);
                assert_eq!(parse(&text), Some((color, form)), "{text}");
            }
        }
    }
}
