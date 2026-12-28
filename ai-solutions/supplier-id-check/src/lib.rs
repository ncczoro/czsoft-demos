//! Checks the numbers a supplier gives you, from 17 countries and three international schemes:
//! bank accounts, tax numbers, company codes and product codes. Every one of them carries check digits,
//! so most typing mistakes can be caught before a payment or a customs entry fails.
//!
//! A valid number can still be the wrong one. Changed bank details are the usual way supplier fraud
//! works, so `review` holds a payment until a person has confirmed the change.

/// Letters and digits only, in capitals.
pub fn clean(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn digits(s: &str, len: usize) -> Result<Vec<u32>, String> {
    let d: Option<Vec<u32>> = s.chars().map(|c| c.to_digit(10)).collect();
    d.filter(|d| d.len() == len)
        .ok_or_else(|| format!("expected {len} digits"))
}

fn weighted(d: &[u32], weights: &[u32]) -> u32 {
    d.iter().zip(weights).map(|(a, b)| a * b).sum()
}

fn ensure(ok: bool) -> Result<(), String> {
    ok.then_some(())
        .ok_or_else(|| "the check digits do not match".into())
}

/// ISO 7064 mod 97-10 over letters (A = 10 … Z = 35) and digits.
fn mod97(s: &str) -> u32 {
    s.chars().fold(0, |rest, c| {
        let v = c.to_digit(36).unwrap_or(0);
        (rest * if v > 9 { 100 } else { 10 } + v) % 97
    })
}

/// Luhn: every second digit from the right is doubled.
fn luhn(d: &[u32]) -> bool {
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &n)| match (i % 2, n * 2) {
            (0, _) => n,
            (_, twice) if twice > 9 => twice - 9,
            (_, twice) => twice,
        })
        .sum();
    sum.is_multiple_of(10)
}

/// ISO 7064 mod 11,10: used for German VAT numbers.
fn mod11_10(d: &[u32]) -> bool {
    let (last, head) = d.split_last().expect("digits");
    let product = head.iter().fold(10, |p, n| {
        let s = (n + p) % 10;
        (if s == 0 { 10 } else { s }) * 2 % 11
    });
    (11 - product) % 10 == *last
}

const IBAN_LENGTHS: &str = "AD24 AE23 AL28 AT20 AZ28 BA20 BE16 BG22 BH22 BR29 CH21 CR22 CY28 CZ24 DE22 DK18 DO28 EE20 EG29 ES24 FI18 FO18 FR27 GB22 GE22 GI23 GL18 GR27 GT28 HR21 HU28 IE22 IL23 IS26 IT27 JO30 KW30 KZ20 LB28 LI21 LT20 LU20 LV21 MC27 MD24 ME22 MK19 MT31 MU30 NL18 NO15 PK24 PL28 PS29 PT25 QA29 RO24 RS22 SA24 SE24 SI19 SK24 SM27 TN24 TR26 UA29 VA22 VG24 XK20";

fn iban(s: &str) -> Result<(), String> {
    if !s.is_ascii() || s.len() < 5 {
        return Err("too short for an IBAN".into());
    }
    let length = IBAN_LENGTHS
        .split(' ')
        .find(|c| c.starts_with(&s[..2]))
        .and_then(|c| c[2..].parse::<usize>().ok())
        .ok_or_else(|| format!("{} is not a country that uses IBANs", &s[..2]))?;
    if s.len() != length {
        return Err(format!(
            "an IBAN from {} has {length} characters, this has {}",
            &s[..2],
            s.len()
        ));
    }
    ensure(mod97(&format!("{}{}", &s[4..], &s[..4])) == 1)
}

fn lei(s: &str) -> Result<(), String> {
    if s.len() != 20 {
        return Err("a legal entity identifier has 20 characters".into());
    }
    ensure(mod97(s) == 1)
}

fn gtin(s: &str) -> Result<(), String> {
    if !matches!(s.len(), 8 | 12 | 13 | 14) {
        return Err("a product code has 8, 12, 13 or 14 digits".into());
    }
    let d = digits(s, s.len())?;
    let sum: u32 = d
        .iter()
        .rev()
        .enumerate()
        .map(|(i, n)| if i % 2 == 0 { *n } else { n * 3 })
        .sum();
    ensure(sum.is_multiple_of(10))
}

/// Takes a country prefix off, if it is there.
fn bare<'a>(s: &'a str, prefix: &str) -> &'a str {
    s.strip_prefix(prefix).unwrap_or(s)
}

fn vat_de(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "DE"), 9)?;
    ensure(d[0] != 0 && mod11_10(&d))
}

fn vat_fr(s: &str) -> Result<(), String> {
    let s = bare(s, "FR");
    if s.len() != 11 {
        return Err("expected 2 check characters and 9 digits".into());
    }
    let d = digits(&s[2..], 9)?;
    let siren: u32 = d.iter().fold(0, |n, x| n * 10 + x);
    match s[..2].parse::<u32>() {
        Ok(key) => ensure(luhn(&d) && key == (12 + 3 * (siren % 97)) % 97),
        // Keys with letters exist; only the company number behind them can be checked here.
        Err(_) => ensure(luhn(&d)),
    }
}

fn vat_it(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "IT"), 11)?;
    // Digits 8 to 10 are the tax office that issued the number.
    let office = d[7] * 100 + d[8] * 10 + d[9];
    if !matches!(office, 1..=100 | 120 | 121 | 888 | 999) {
        return Err(format!("{office:03} is not an Italian tax office"));
    }
    ensure(luhn(&d) && d[..7].iter().any(|n| *n > 0))
}

fn vat_be(s: &str) -> Result<(), String> {
    let s = bare(s, "BE");
    let d = digits(s, 10)?;
    let head: u32 = s[..8].parse().expect("digits");
    ensure(d[0] <= 1 && 97 - head % 97 == d[8] * 10 + d[9])
}

fn vat_nl(s: &str) -> Result<(), String> {
    let s = bare(s, "NL");
    if s.len() != 12 || s.as_bytes()[9] != b'B' {
        return Err("expected 9 digits, B and 2 digits".into());
    }
    let d = digits(&s[..9], 9)?;
    if digits(&s[10..], 2)? == [0, 0] {
        return Err("the number after B starts at 01".into());
    }
    // Company numbers pass the older mod 11 test, sole traders' numbers since 2020 mod 97.
    let eleven = weighted(&d, &[9, 8, 7, 6, 5, 4, 3, 2]) % 11 == d[8];
    ensure(eleven || mod97(&format!("NL{s}")) == 1)
}

fn vat_pl(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "PL"), 10)?;
    ensure(weighted(&d, &[6, 5, 7, 2, 3, 4, 5, 6, 7]) % 11 == d[9])
}

fn vat_pt(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "PT"), 9)?;
    let check = (11 - weighted(&d, &[9, 8, 7, 6, 5, 4, 3, 2]) % 11) % 11 % 10;
    ensure(d[0] != 0 && check == d[8])
}

fn vat_at(s: &str) -> Result<(), String> {
    let s = bare(s, "AT");
    let d = digits(bare(s, "U"), 8)?;
    if !s.starts_with('U') {
        return Err("an Austrian number starts with U".into());
    }
    let sum: u32 = d[..7]
        .iter()
        .enumerate()
        .map(|(i, n)| {
            if i % 2 == 0 {
                *n
            } else {
                n * 2 / 10 + n * 2 % 10
            }
        })
        .sum();
    ensure((96 - sum) % 10 == d[7])
}

fn vat_gb(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "GB"), 9)?;
    let sum = weighted(&d, &[8, 7, 6, 5, 4, 3, 2, 10, 1]) % 97;
    // A second series, from 100 upwards, leaves 42 or 55.
    ensure(sum == 0 || (matches!(sum, 42 | 55) && d[0] > 0))
}

fn uid_ch(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "CHE"), 9)?;
    ensure((11 - weighted(&d, &[5, 4, 3, 2, 7, 6, 5, 4]) % 11) % 11 == d[8])
}

fn routing_us(s: &str) -> Result<(), String> {
    let d = digits(s, 9)?;
    ensure(weighted(&d, &[3, 7, 1, 3, 7, 1, 3, 7, 1]).is_multiple_of(10))
}

fn abn_au(s: &str) -> Result<(), String> {
    let d = digits(s, 11)?;
    let sum = weighted(&d, &[10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19]);
    ensure(d[0] > 0 && (sum - 10).is_multiple_of(89))
}

fn gstin_in(s: &str) -> Result<(), String> {
    let b = s.as_bytes();
    let shape = b.len() == 15
        && s[..2]
            .parse::<u32>()
            .is_ok_and(|state| (1..=38).contains(&state))
        && b[2..7].iter().all(u8::is_ascii_uppercase)
        && b[7..11].iter().all(u8::is_ascii_digit)
        && b[11].is_ascii_uppercase()
        && b[12] != b'0'
        && b[13] == b'Z';
    if !shape {
        return Err(
            "expected a state code, a PAN, an entity number, Z and a check character".into(),
        );
    }
    let sum: u32 = s
        .chars()
        .take(14)
        .enumerate()
        .map(|(i, c)| {
            let v = c.to_digit(36).unwrap_or(0) * (1 + i as u32 % 2);
            v / 36 + v % 36
        })
        .sum();
    ensure(s.chars().nth(14).and_then(|c| c.to_digit(36)) == Some((36 - sum % 36) % 36))
}

/// Since July 2026 new Brazilian company numbers may contain letters; a character counts as its
/// ASCII code less 48.
fn cnpj_br(s: &str) -> Result<(), String> {
    if s.len() != 14 {
        return Err("expected 14 characters".into());
    }
    let check = digits(&s[12..], 2)?;
    let v: Vec<u32> = s.bytes().map(|b| u32::from(b) - 48).collect();
    let digit = |n: usize| {
        let sum: u32 = v[..n]
            .iter()
            .rev()
            .zip((2..=9).cycle())
            .map(|(a, w)| a * w)
            .sum();
        match sum % 11 {
            0 | 1 => 0,
            r => 11 - r,
        }
    };
    ensure(v[..12].iter().any(|n| *n > 0) && check == [digit(12), digit(13)])
}

fn uscc_cn(s: &str) -> Result<(), String> {
    const ALPHABET: &str = "0123456789ABCDEFGHJKLMNPQRTUWXY";
    let v: Option<Vec<usize>> = s.chars().map(|c| ALPHABET.find(c)).collect();
    let v = v
        .filter(|v| v.len() == 18)
        .ok_or("expected 18 characters without I, O, S, V, Z")?;
    digits(&s[2..8], 6)?;
    let mut weight = 1;
    let mut sum = 0;
    for n in &v[..17] {
        sum += n * weight;
        weight = weight * 3 % 31;
    }
    ensure((31 - sum % 31) % 31 == v[17])
}

fn corporate_jp(s: &str) -> Result<(), String> {
    let d = digits(bare(s, "T"), 13)?;
    let sum: u32 = d[1..]
        .iter()
        .rev()
        .enumerate()
        .map(|(i, n)| n * (1 + i as u32 % 2))
        .sum();
    ensure(9 - sum % 9 == d[0])
}

fn tax_vn(s: &str) -> Result<(), String> {
    if !matches!(s.len(), 10 | 13) {
        return Err("expected 10 digits, or 13 for a branch".into());
    }
    let d = digits(&s[..10], 10)?;
    digits(&s[10..], s.len() - 10)?;
    let sum = weighted(&d, &[31, 29, 23, 19, 17, 13, 7, 5, 3]);
    ensure(10 - sum % 11 == d[9])
}

pub struct Kind {
    pub code: &'static str,
    pub name: &'static str,
    /// A documented example.
    pub example: &'static str,
    check: fn(&str) -> Result<(), String>,
}

const fn kind(
    code: &'static str,
    name: &'static str,
    example: &'static str,
    check: fn(&str) -> Result<(), String>,
) -> Kind {
    Kind {
        code,
        name,
        example,
        check,
    }
}

pub const KINDS: [Kind; 20] = [
    kind(
        "iban",
        "IBAN bank account",
        "GB82 WEST 1234 5698 7654 32",
        iban,
    ),
    kind(
        "lei",
        "Legal entity identifier",
        "213800KUD8LAJWSQ9D15",
        lei,
    ),
    kind("gtin", "Product code (EAN, UPC)", "978-0-471-11709-4", gtin),
    kind("de-vat", "Germany, VAT number", "DE 136,695 976", vat_de),
    kind("fr-vat", "France, VAT number", "FR 40 303 265 045", vat_fr),
    kind("it-vat", "Italy, VAT number", "IT 00743110157", vat_it),
    kind("be-vat", "Belgium, VAT number", "BE 0428.759.497", vat_be),
    kind(
        "nl-vat",
        "Netherlands, VAT number",
        "NL004495445B01",
        vat_nl,
    ),
    kind("pl-vat", "Poland, VAT number", "PL 8567346215", vat_pl),
    kind("pt-vat", "Portugal, VAT number", "PT 501 964 843", vat_pt),
    kind("at-vat", "Austria, VAT number", "ATU13585627", vat_at),
    kind(
        "gb-vat",
        "United Kingdom, VAT number",
        "GB 980 7806 84",
        vat_gb,
    ),
    kind(
        "ch-uid",
        "Switzerland, company number",
        "CHE-100.155.212",
        uid_ch,
    ),
    kind(
        "us-aba",
        "United States, bank routing number",
        "111000025",
        routing_us,
    ),
    kind(
        "au-abn",
        "Australia, business number",
        "83 914 571 673",
        abn_au,
    ),
    kind("in-gstin", "India, GST number", "27AAPFU0939F1ZV", gstin_in),
    kind(
        "br-cnpj",
        "Brazil, company number",
        "12.ABC.345/01DE-35",
        cnpj_br,
    ),
    kind(
        "cn-uscc",
        "China, social credit code",
        "91110000600037341L",
        uscc_cn,
    ),
    kind(
        "jp-cn",
        "Japan, corporate number",
        "5-8356-7825-6246",
        corporate_jp,
    ),
    kind("vn-tax", "Vietnam, tax code", "0100233488", tax_vn),
];

pub fn find(code: &str) -> Option<&'static Kind> {
    KINDS.iter().find(|k| k.code == code)
}

/// Checks one number. Spaces, dots and dashes do not matter.
pub fn check(code: &str, number: &str) -> Result<(), String> {
    let kind = find(code).ok_or_else(|| format!("unknown kind {code}"))?;
    if !number.is_ascii() {
        return Err("contains a character that is not a Latin letter or digit".into());
    }
    (kind.check)(&clean(number))
}

#[derive(Clone, Debug)]
pub struct Supplier {
    pub name: String,
    /// Kind and number of the tax identifier.
    pub tax: (String, String),
    pub iban: String,
}

/// Why a payment to these bank details should wait for a person. Empty means nothing stands out.
pub fn review(
    supplier: &Supplier,
    new_iban: &str,
    others: &[Supplier],
    confirmed: bool,
) -> Vec<String> {
    let mut reasons = Vec::new();
    if let Err(e) = check(&supplier.tax.0, &supplier.tax.1) {
        reasons.push(format!("tax number {}: {e}", supplier.tax.1));
    }
    let new = clean(new_iban);
    if let Err(e) = check("iban", new_iban) {
        reasons.push(format!("bank account {new_iban}: {e}"));
        return reasons;
    }
    let bank = &new[..2];
    let home = supplier.tax.0[..2].to_uppercase();
    if IBAN_LENGTHS.split(' ').any(|c| c.starts_with(&home)) && bank != home {
        reasons.push(format!(
            "the account is in {bank}, the supplier is registered in {home}"
        ));
    }
    if new != clean(&supplier.iban) && !confirmed {
        reasons
            .push("the bank account changed: call the supplier on a number you already had".into());
    }
    if let Some(o) = others
        .iter()
        .find(|o| o.name != supplier.name && clean(&o.iban) == new)
    {
        reasons.push(format!(
            "the same account belongs to another supplier, {}",
            o.name
        ));
    }
    reasons
}

/// All numbers one typing mistake away: each digit changed, each pair of neighbours swapped.
pub fn mistakes(number: &str) -> (Vec<String>, Vec<String>) {
    let c: Vec<char> = clean(number).chars().collect();
    let mut changed = Vec::new();
    let mut swapped = Vec::new();
    for i in 0..c.len() {
        if c[i].is_ascii_digit() {
            for d in '0'..='9' {
                if d != c[i] {
                    let mut m = c.clone();
                    m[i] = d;
                    changed.push(m.into_iter().collect());
                }
            }
        }
        if i + 1 < c.len() && c[i] != c[i + 1] && c[i].is_ascii_digit() == c[i + 1].is_ascii_digit()
        {
            let mut m = c.clone();
            m.swap(i, i + 1);
            swapped.push(m.into_iter().collect());
        }
    }
    (changed, swapped)
}

/// A random number that passes the check, made by changing the digits of the example.
pub fn random(kind: &Kind, rng: &mut czai::ml::Rng) -> String {
    let template = clean(kind.example);
    loop {
        // The country prefix of an IBAN fixes its length, so it stays.
        let candidate: String = template
            .chars()
            .map(|c| {
                if c.is_ascii_digit() {
                    char::from(b'0' + rng.range(0, 10) as u8)
                } else {
                    c
                }
            })
            .collect();
        if check(kind.code, &candidate).is_ok() {
            return candidate;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::Rng;

    #[test]
    fn documented_examples_are_valid() {
        for k in &KINDS {
            assert_eq!(check(k.code, k.example), Ok(()), "{}", k.name);
        }
        for (code, number) in [
            ("iban", "DE89 3704 0044 0532 0130 00"),
            ("iban", "NL91ABNA0417164300"),
            ("gtin", "73513537"),
            ("br-cnpj", "11.222.333/0001-81"),
            ("vn-tax", "0100233488-001"),
            ("fr-vat", "FR 83 404 833 048"),
        ] {
            assert_eq!(check(code, number), Ok(()), "{number}");
        }
    }

    #[test]
    fn wrong_length_country_or_characters_are_explained() {
        assert!(
            check("iban", "DE89 3704 0044")
                .unwrap_err()
                .contains("22 characters")
        );
        assert!(
            check("iban", "US89 3704 0044 0532")
                .unwrap_err()
                .contains("not a country")
        );
        assert!(check("de-vat", "DE12345").is_err());
        assert!(
            check("iban", "GВ82 WEST 1234 5698 7654 32").is_err(),
            "a Cyrillic letter is not a B"
        );
        for k in &KINDS {
            for odd in ["", "0", "é", "ABC", "00000000000000"] {
                let _ = check(k.code, odd); // never panics
            }
        }
    }

    #[test]
    fn mod_97_catches_every_single_mistake() {
        let mut rng = Rng::new(4);
        for code in ["iban", "lei"] {
            let kind = find(code).unwrap();
            for _ in 0..50 {
                let (changed, swapped) = mistakes(&random(kind, &mut rng));
                assert!(
                    changed
                        .iter()
                        .chain(&swapped)
                        .all(|m| check(code, m).is_err())
                );
            }
        }
    }

    fn supplier(name: &str, iban: &str) -> Supplier {
        Supplier {
            name: name.into(),
            tax: ("de-vat".into(), "DE136695976".into()),
            iban: iban.into(),
        }
    }

    #[test]
    fn changed_or_foreign_bank_details_wait_for_a_person() {
        let a = supplier("Muster Metall", "DE89 3704 0044 0532 0130 00");
        assert!(review(&a, "DE89370400440532013000", &[], false).is_empty());
        let changed = review(&a, "GB82WEST12345698765432", &[], false);
        assert_eq!(changed.len(), 2, "{changed:?}");
        assert_eq!(review(&a, "GB82WEST12345698765432", &[], true).len(), 1);
        let b = supplier("Other", "NL91ABNA0417164300");
        let shared = review(&a, "NL91 ABNA 0417 1643 00", &[b], true);
        assert!(
            shared.iter().any(|r| r.contains("another supplier")),
            "{shared:?}"
        );
    }
}
