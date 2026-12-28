//! EAN-13 bar codes: written as 95 stripes, and read back from the picture without a model.

const LEFT: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];
/// Which of the first six digits use the mirrored pattern; this encodes the very first digit.
const PARITY: [&str; 10] = [
    "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL",
    "LGGLGL",
];

/// Thirteenth digit for the first twelve.
pub fn check_digit(twelve: &str) -> u32 {
    let sum: u32 = twelve
        .chars()
        .filter_map(|c| c.to_digit(10))
        .zip([1, 3].into_iter().cycle())
        .map(|(d, w)| d * w)
        .sum();
    (10 - sum % 10) % 10
}

pub fn valid(ean: &str) -> bool {
    ean.len() == 13
        && ean.chars().all(|c| c.is_ascii_digit())
        && ean.ends_with(&check_digit(&ean[..12]).to_string())
}

fn invert(p: &str) -> String {
    p.chars()
        .map(|c| if c == '0' { '1' } else { '0' })
        .collect()
}

fn pattern(d: usize, kind: char) -> String {
    match kind {
        'L' => LEFT[d].into(),
        'R' => invert(LEFT[d]),
        // The mirror image of the right-hand pattern.
        _ => invert(LEFT[d]).chars().rev().collect(),
    }
}

/// 95 stripes, 1 is dark.
pub fn stripes(ean: &str) -> String {
    let d: Vec<usize> = ean
        .chars()
        .filter_map(|c| c.to_digit(10))
        .map(|d| d as usize)
        .collect();
    let left: String = d[1..7]
        .iter()
        .zip(PARITY[d[0]].chars())
        .map(|(d, k)| pattern(*d, k))
        .collect();
    let right: String = d[7..13].iter().map(|d| pattern(*d, 'R')).collect();
    format!("101{left}01010{right}101")
}

/// Reads one row of a picture, 0 black to 255 white. `None` if it is not a clean EAN-13 with a valid check digit.
pub fn read_row(row: &[u8]) -> Option<String> {
    let dark: Vec<bool> = row.iter().map(|p| *p < 128).collect();
    let (first, last) = (
        dark.iter().position(|d| *d)?,
        dark.iter().rposition(|d| *d)?,
    );
    let width = (last + 1 - first) as f64 / 95.0;
    if width < 1.0 {
        return None;
    }
    let s: String = (0..95)
        .map(|i| {
            if dark[first + ((i as f64 + 0.5) * width) as usize] {
                '1'
            } else {
                '0'
            }
        })
        .collect();
    if &s[..3] != "101" || &s[45..50] != "01010" || &s[92..] != "101" {
        return None;
    }
    let digit = |p: &str, kinds: &str| {
        kinds
            .chars()
            .find_map(|k| (0..10).find(|d| pattern(*d, k) == p).map(|d| (d, k)))
    };
    let left: Vec<(usize, char)> = (0..6)
        .map(|i| digit(&s[3 + 7 * i..10 + 7 * i], "LG"))
        .collect::<Option<_>>()?;
    let right: Vec<(usize, char)> = (0..6)
        .map(|i| digit(&s[50 + 7 * i..57 + 7 * i], "R"))
        .collect::<Option<_>>()?;
    let kinds: String = left.iter().map(|(_, k)| *k).collect();
    let first = PARITY.iter().position(|p| *p == kinds)?;
    let ean: String = std::iter::once(first)
        .chain(left.iter().chain(&right).map(|(d, _)| *d))
        .map(|d| d.to_string())
        .collect();
    valid(&ean).then_some(ean)
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::Rng;

    #[test]
    fn a_known_code() {
        // The example on Wikipedia's page about the format.
        assert!(valid("4003994155486") && !valid("4003994155485"));
        assert!(stripes("4003994155486").starts_with("1010001101010011101111010001011"));
        assert_eq!(stripes("4003994155486").len(), 95);
    }

    #[test]
    fn written_codes_are_read_back() {
        let mut rng = Rng::new(1);
        for width in [2, 3] {
            for _ in 0..500 {
                let twelve: String = (0..12)
                    .map(|_| char::from(b'0' + rng.range(0, 10) as u8))
                    .collect();
                let ean = format!("{twelve}{}", check_digit(&twelve));
                let mut row = vec![250u8; 30];
                row.extend(
                    stripes(&ean)
                        .chars()
                        .flat_map(|c| vec![if c == '1' { 20 } else { 240 }; width]),
                );
                row.extend([250u8; 30]);
                assert_eq!(read_row(&row), Some(ean));
            }
        }
        assert_eq!(read_row(&[255; 400]), None);
    }
}
