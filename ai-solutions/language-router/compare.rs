//! Asks the library whatlang the same sentences, limited to the languages it shares with this demo.
//!
//! It needs whatlang, which the demos themselves do not use, so it is no part of the workspace:
//!
//!     cargo new whatlang-check && cd whatlang-check && cargo add whatlang@0.18
//!     cp ../language-router/compare.rs src/main.rs
//!     cargo run --release -- flores200_dataset/devtest
//!
//! The folder is the one of FLORES-200 that `language-router --check` reads.

use whatlang::{Detector, Lang};

#[rustfmt::skip]
const LANGUAGES: [(&str, Lang); 35] = [
    ("arb_Arab", Lang::Ara), ("bul_Cyrl", Lang::Bul), ("cat_Latn", Lang::Cat), ("ces_Latn", Lang::Ces),
    ("dan_Latn", Lang::Dan), ("deu_Latn", Lang::Deu), ("ell_Grek", Lang::Ell), ("eng_Latn", Lang::Eng),
    ("spa_Latn", Lang::Spa), ("est_Latn", Lang::Est), ("fin_Latn", Lang::Fin), ("fra_Latn", Lang::Fra),
    ("heb_Hebr", Lang::Heb), ("hin_Deva", Lang::Hin), ("hrv_Latn", Lang::Hrv), ("hun_Latn", Lang::Hun),
    ("ind_Latn", Lang::Ind), ("ita_Latn", Lang::Ita), ("jpn_Jpan", Lang::Jpn), ("kor_Hang", Lang::Kor),
    ("lit_Latn", Lang::Lit), ("nld_Latn", Lang::Nld), ("nob_Latn", Lang::Nob), ("pol_Latn", Lang::Pol),
    ("por_Latn", Lang::Por), ("ron_Latn", Lang::Ron), ("rus_Cyrl", Lang::Rus), ("slk_Latn", Lang::Slk),
    ("slv_Latn", Lang::Slv), ("swe_Latn", Lang::Swe), ("tha_Thai", Lang::Tha), ("tur_Latn", Lang::Tur),
    ("ukr_Cyrl", Lang::Ukr), ("vie_Latn", Lang::Vie), ("zho_Hans", Lang::Cmn),
];

fn main() {
    let folder = std::env::args().nth(1).expect("the folder with the .devtest files");
    let detector = Detector::with_allowlist(LANGUAGES.iter().map(|(_, l)| *l).collect());
    for length in [usize::MAX, 8, 5, 3] {
        let (mut all, mut right, mut sure, mut sure_and_right) = (0, 0, 0, 0);
        for (file, language) in &LANGUAGES {
            let path = format!("{folder}/{file}.devtest");
            for line in std::fs::read_to_string(&path).expect(&path).lines() {
                let text = if length == usize::MAX {
                    line.to_string()
                } else {
                    line.split_whitespace().take(length).collect::<Vec<_>>().join(" ")
                };
                all += 1;
                if let Some(found) = detector.detect(&text) {
                    let hit = usize::from(found.lang() == *language);
                    right += hit;
                    if found.is_reliable() {
                        sure += 1;
                        sure_and_right += hit;
                    }
                }
            }
        }
        let share = |part: usize, of: usize| 100.0 * part as f64 / of as f64;
        let name = if length == usize::MAX { "whole sentences".into() } else { format!("first {length} words") };
        println!(
            "{name}: {all} texts, {:.1}% right, reliable {:.1}%, right when reliable {:.1}%",
            share(right, all),
            share(sure, all),
            share(sure_and_right, sure)
        );
    }
}
