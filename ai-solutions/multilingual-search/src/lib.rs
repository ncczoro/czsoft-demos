//! Help articles in one language, questions in any: finds the right article without translating.
//!
//! An embedding model turns texts into points, near each other when they mean the same, whatever the
//! language. The program cuts articles into passages, keeps their points, and answers a question with the
//! nearest one. When nothing is near enough it says so instead of showing the least wrong article.

use czai::embed::{Embedder, dot};
use czai::llm::Error;
use czai::search::Bm25;
use czai::text::sentences;

pub struct Article {
    pub title: &'static str,
    pub text: &'static str,
}

/// A piece of an article, small enough to be about one thing.
#[derive(Clone, Debug)]
pub struct Passage {
    pub article: usize,
    pub text: String,
}

/// Passages of up to three sentences, each with the title in front.
pub fn passages(articles: &[(String, String)]) -> Vec<Passage> {
    articles
        .iter()
        .enumerate()
        .flat_map(|(i, (title, text))| {
            let all = sentences(text);
            all.chunks(3)
                .map(|c| Passage {
                    article: i,
                    text: format!("{title}. {}", c.join(" ")),
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub struct Index {
    pub passages: Vec<Passage>,
    points: Vec<Vec<f64>>,
    words: Bm25,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub article: usize,
    pub score: f64,
    pub passage: String,
}

/// Below this similarity no article is shown. Chosen on the questions used while writing.
pub const NEAR: f64 = 0.52;

impl Index {
    pub fn build(embedder: &dyn Embedder, articles: &[(String, String)]) -> Result<Index, Error> {
        let passages = passages(articles);
        let texts: Vec<&str> = passages.iter().map(|p| p.text.as_str()).collect();
        let mut points = Vec::new();
        for part in texts.chunks(32) {
            points.extend(embedder.embed(part)?);
        }
        Ok(Index {
            words: Bm25::new(&texts),
            passages,
            points,
        })
    }

    /// Articles by meaning, best first, each with its best passage.
    pub fn nearest(&self, point: &[f64], k: usize) -> Vec<Hit> {
        self.best(self.points.iter().map(|p| dot(p, point)).collect(), k)
    }

    /// Articles by shared words, as most search boxes do it.
    pub fn by_words(&self, question: &str, k: usize) -> Vec<Hit> {
        let mut scores = vec![0.0; self.passages.len()];
        for (i, s) in self.words.search(question, self.passages.len()) {
            scores[i] = s;
        }
        self.best(scores, k)
            .into_iter()
            .filter(|h| h.score > 0.0)
            .collect()
    }

    fn best(&self, scores: Vec<f64>, k: usize) -> Vec<Hit> {
        let mut order: Vec<usize> = (0..scores.len()).collect();
        order.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
        let mut out: Vec<Hit> = Vec::new();
        for i in order {
            if out.len() == k {
                break;
            }
            let p = &self.passages[i];
            if !out.iter().any(|h| h.article == p.article) {
                out.push(Hit {
                    article: p.article,
                    score: scores[i],
                    passage: p.text.clone(),
                });
            }
        }
        out
    }

    /// The article for a question, or `None`: then a person should answer.
    pub fn answer(&self, embedder: &dyn Embedder, question: &str) -> Result<Option<Hit>, Error> {
        let point = embedder.embed(&[question])?.remove(0);
        Ok(self
            .nearest(&point, 1)
            .into_iter()
            .next()
            .filter(|h| h.score >= NEAR))
    }
}

pub fn library() -> Vec<(String, String)> {
    ARTICLES
        .iter()
        .map(|a| (a.title.to_string(), a.text.to_string()))
        .collect()
}

const fn a(title: &'static str, text: &'static str) -> Article {
    Article { title, text }
}

/// Help pages of an invented shop for bicycles, in English only.
pub const ARTICLES: [Article; 16] = [
    a(
        "Return a product",
        "You can send back unused goods within 30 days. Print the label from your account and take the parcel to any post office. The money is back on your card within five working days after we receive it.",
    ),
    a(
        "Change the delivery address",
        "The address can be changed until the parcel is packed. Open the order and choose Edit address. Once it has left us, only the carrier can redirect it.",
    ),
    a(
        "Battery care",
        "Keep the battery of your e-bike between 20 and 80 percent when you do not ride for weeks. Store it dry and above 5 degrees. Never charge it when it is frozen.",
    ),
    a(
        "Puncture",
        "Take the wheel out and find the hole in water. Roughen the tube, apply glue and press the patch on for two minutes. If the hole is at the valve, the tube has to be replaced.",
    ),
    a(
        "Forgotten password",
        "Choose Forgotten password on the sign-in page and enter your e-mail address. The link we send works for one hour. If nothing arrives, look in the spam folder.",
    ),
    a(
        "Pay by instalments",
        "Orders over 300 euros can be paid in 6 or 12 monthly instalments. The bank checks your application within a few minutes. The first instalment is due one month after delivery.",
    ),
    a(
        "Warranty",
        "Frames have a warranty of five years, other parts of two years. Wear, such as brake pads and tyres, is not covered. Send us a photo of the damage and the receipt.",
    ),
    a(
        "Choose the frame size",
        "Measure the inside of your leg in centimetres and multiply it by 0.66 for a road bike or 0.61 for a mountain bike. Between two sizes, take the smaller one for sport and the larger one for touring.",
    ),
    a(
        "Adjust the brakes",
        "Turn the barrel adjuster on the lever outwards until the pads almost touch the rim. The lever must not touch the handlebar. If the brake squeals, clean the rim with alcohol.",
    ),
    a(
        "Invoice for a company",
        "Enter the company name and tax number before you pay. We cannot add them afterwards, but we can cancel the order and book it again on the same day.",
    ),
    a(
        "Child seat",
        "Child seats fit frames with tubes from 28 to 40 millimetres. A child can ride along from nine months, when it can sit by itself, up to 22 kilograms. Always put a helmet on the child.",
    ),
    a(
        "Stolen bicycle",
        "Report the theft to the police with the frame number, which you find under the bottom bracket or on the receipt. Send the police report to your insurance. We can block the electronic lock of an e-bike for you.",
    ),
    a(
        "Delete the account",
        "Under Settings, Privacy, you can delete your account. Orders of the last ten years stay with us because tax law demands it, but nobody uses them for anything else.",
    ),
    a(
        "Order still not here",
        "Most parcels arrive within three working days. If the tracking has not moved for five days, write to us and we start a search with the carrier. After two weeks we send the goods again or give the money back.",
    ),
    a(
        "Gift voucher",
        "Vouchers are valid for three years and can be used in parts. Enter the code in the basket. They cannot be paid out in cash.",
    ),
    a(
        "Test ride",
        "Every shop has bicycles for a test ride. Bring an identity card and take one for up to an hour. E-bikes should be booked a day before.",
    ),
];

pub struct Question {
    pub language: &'static str,
    pub text: &'static str,
    /// Number of the article; `None` when none answers it.
    pub article: Option<usize>,
}

const fn q(language: &'static str, text: &'static str, article: Option<usize>) -> Question {
    Question {
        language,
        text,
        article,
    }
}

/// Invented questions, without the words of the article where possible. The limit was chosen with these.
pub const QUESTIONS: [Question; 32] = [
    q(
        "Spanish",
        "No me gusta el casco que compré, ¿puedo devolverlo y recuperar mi dinero?",
        Some(0),
    ),
    q("Spanish", "¿Qué hago si me han robado la bici?", Some(11)),
    q(
        "Spanish",
        "¿Reparáis también patinetes eléctricos de otras marcas?",
        None,
    ),
    q(
        "Spanish",
        "He pinchado una rueda, ¿cómo la arreglo?",
        Some(3),
    ),
    q(
        "French",
        "Mon colis est bloqué depuis une semaine, que faire ?",
        Some(13),
    ),
    q(
        "French",
        "Je me suis trompé de rue, est-ce trop tard pour corriger ?",
        Some(1),
    ),
    q(
        "French",
        "À partir de quel âge mon bébé peut-il monter derrière moi ?",
        Some(10),
    ),
    q("French", "Cherchez-vous des vendeurs pour l'été ?", None),
    q(
        "German",
        "Ich komme nicht mehr in mein Konto, was nun?",
        Some(4),
    ),
    q(
        "German",
        "Wie lagere ich den Akku über den Winter?",
        Some(2),
    ),
    q("German", "Kann ich das Rad in Raten bezahlen?", Some(5)),
    q("German", "Verkauft ihr auch gebrauchte Autos?", None),
    q(
        "Vietnamese",
        "Khung xe bị nứt sau ba năm, có được bảo hành không?",
        Some(6),
    ),
    q("Vietnamese", "Tôi cao 1m65 thì nên mua xe cỡ nào?", Some(7)),
    q(
        "Vietnamese",
        "Phanh kêu rít mỗi khi bóp, xử lý thế nào?",
        Some(8),
    ),
    q("Vietnamese", "Cửa hàng có giữ chó giúp khách không?", None),
    q("Japanese", "会社名で領収書をもらえますか？", Some(9)),
    q("Japanese", "退会して個人情報を消してほしいです。", Some(12)),
    q("Japanese", "買う前に乗ってみることはできますか？", Some(15)),
    q("Japanese", "明日の天気は雨ですか？", None),
    q(
        "Arabic",
        "هل يمكنني استخدام جزء من قيمة قسيمة الهدية الآن والباقي لاحقاً؟",
        Some(14),
    ),
    q("Arabic", "نسيت كلمة السر ولم تصلني الرسالة", Some(4)),
    q("Arabic", "سُرقت دراجتي أمس، ماذا أفعل؟", Some(11)),
    q("Arabic", "هل لديكم وظائف شاغرة؟", None),
    q("Hindi", "मेरा पार्सल अभी तक नहीं आया, क्या करूँ?", Some(13)),
    q("Hindi", "क्या मैं हर महीने थोड़ा-थोड़ा भुगतान कर सकता हूँ?", Some(5)),
    q("Hindi", "टायर पंचर हो गया है, कैसे ठीक करूँ?", Some(3)),
    q("Hindi", "क्या आप घर की सफाई भी करते हैं?", None),
    q(
        "Portuguese",
        "Mudei de casa, consigo alterar para onde vai a encomenda?",
        Some(1),
    ),
    q(
        "Portuguese",
        "A bateria pode ficar na garagem gelada?",
        Some(2),
    ),
    q(
        "Portuguese",
        "Quanto tempo tenho para devolver as luvas?",
        Some(0),
    ),
    q("Portuguese", "Vocês fazem seguro de vida?", None),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::embed::Table;

    #[test]
    fn long_articles_become_several_passages_with_their_title() {
        let long = "One. Two. Three. Four. Five.".to_string();
        let p = passages(&[
            ("Title".into(), long),
            ("Short".into(), "Only this.".into()),
        ]);
        let texts: Vec<&str> = p.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Title. One. Two. Three.",
                "Title. Four. Five.",
                "Short. Only this."
            ]
        );
    }

    #[test]
    fn the_nearest_article_wins_and_far_ones_are_not_shown() {
        let articles = [
            ("Tyres".to_string(), "Mend it.".to_string()),
            ("Money".to_string(), "Pay later.".to_string()),
        ];
        let e = Table::default()
            .with("Tyres. Mend it.", &[1.0, 0.0, 0.0])
            .with("Money. Pay later.", &[0.0, 1.0, 0.0])
            .with("Reifen kaputt", &[0.9, 0.2, 0.3])
            .with("Wetter morgen?", &[0.1, 0.1, 1.0]);
        let index = Index::build(&e, &articles).unwrap();
        assert_eq!(
            index.answer(&e, "Reifen kaputt").unwrap().unwrap().article,
            0
        );
        assert_eq!(index.answer(&e, "Wetter morgen?").unwrap(), None);
        // By words there is nothing to find.
        assert!(index.by_words("Reifen kaputt", 3).is_empty());
    }

    #[test]
    fn an_article_appears_once_with_its_best_passage() {
        let articles = [("A".to_string(), "One. Two. Three. Four.".to_string())];
        let e = Table::default()
            .with("A. One. Two. Three.", &[1.0, 0.0])
            .with("A. Four.", &[0.0, 1.0]);
        let hits = Index::build(&e, &articles).unwrap().nearest(&[0.1, 0.9], 5);
        assert_eq!((hits.len(), hits[0].passage.as_str()), (1, "A. Four."));
    }
}
