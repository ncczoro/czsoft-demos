//! Themes in open survey answers, without a model.
//!
//! Answers become TF-IDF vectors (words and word pairs, accents removed, filler words dropped).
//! k-means groups them for several k; the silhouette score picks the k where groups are most
//! clearly apart. Each theme is named by its heaviest terms and shown with the answer nearest its
//! centre, so a person can rename it in a second.

use czai::ml::{Rng, kmeans, silhouette};
use czai::search::TfIdf;
use czai::text;

const FILLER: &[&str] = &[
    "va", "la", "cua", "co", "thi", "ma", "rat", "qua", "cho", "em", "minh", "toi", "shop", "nen",
    "duoc", "khi", "nay", "do", "cung", "voi", "nhe", "a", "oi", "hon", "lam", "nhu", "mot", "cac",
    "nhung", "se", "da", "dang", "bi", "o", "tu", "trong", "de", "thay", "vay", "nua", "neu", "hy",
    "vong", "mong", "muon", "can", "hay", "noi", "chung", "gop", "lan", "cam", "on",
];

/// Words without filler, plus pairs of words that stand next to each other in the answer (not across
/// a comma or a dropped filler word), so pairs are real phrases: "giao hang", "phi ship".
pub fn tokens(answer: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut pairs = Vec::new();
    for chunk in answer.split([',', '.', ';', '!', '?', ':']) {
        let mut previous: Option<String> = None;
        for w in text::words(chunk) {
            if FILLER.contains(&w.as_str()) || w.len() < 2 {
                previous = None;
                continue;
            }
            if let Some(p) = &previous {
                pairs.push(format!("{p} {w}"));
            }
            previous = Some(w.clone());
            words.push(w);
        }
    }
    [words, pairs].concat()
}

#[derive(Debug)]
pub struct Theme {
    pub name: String,
    pub size: usize,
    pub example: String,
    pub members: Vec<usize>,
}

#[derive(Debug)]
pub struct Themes {
    /// Groups k-means started with, before similar ones were merged.
    pub started_with: usize,
    pub themes: Vec<Theme>,
    /// Silhouette of the final grouping (−1 to 1; text rarely scores high).
    pub silhouette: f64,
}

fn unit(v: Vec<f64>) -> Vec<f64> {
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm == 0.0 {
        v
    } else {
        v.into_iter().map(|x| x / norm).collect()
    }
}

fn centroid(points: &[Vec<f64>], members: &[usize]) -> Vec<f64> {
    let mut c = vec![0.0; points.first().map_or(0, Vec::len)];
    for &m in members {
        for (a, b) in c.iter_mut().zip(&points[m]) {
            *a += b;
        }
    }
    unit(c)
}

/// The most common way a folded term was written in answers that have accents ("dong goi" ->
/// "đóng gói"), so theme names read naturally.
fn surface_forms(answers: &[String]) -> std::collections::HashMap<String, String> {
    let mut counts: std::collections::HashMap<String, std::collections::HashMap<String, usize>> =
        Default::default();
    for a in answers {
        let words: Vec<String> = text::nfc(&a.to_lowercase())
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect();
        for n in 1..=2 {
            for w in words.windows(n) {
                let surface = w.join(" ");
                *counts
                    .entry(text::fold(&surface))
                    .or_default()
                    .entry(surface)
                    .or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .map(|(k, v)| {
            (
                k,
                v.into_iter()
                    .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
                    .map(|x| x.0)
                    .unwrap_or_default(),
            )
        })
        .collect()
}

/// Two groups whose centres are at least this similar (cosine) are one theme.
pub const MERGE_SIMILARITY: f64 = 0.2;

/// Over-clusters into `k` groups with k-means (best of several starts), then merges groups whose
/// centres are similar, so the number of themes comes from the answers rather than a guess.
pub fn find_themes(answers: &[String], k: usize, seed: u64) -> Themes {
    let docs: Vec<Vec<String>> = answers.iter().map(|a| tokens(a)).collect();
    let tfidf = TfIdf::fit(&docs);
    let points: Vec<Vec<f64>> = docs.iter().map(|d| tfidf.dense(&tfidf.vector(d))).collect();
    let k = k.min(points.len()).max(1);
    let (_, assign) = (0..4)
        .map(|r| {
            let mut rng = Rng::new(seed + r * 7919);
            let (assign, centroids) = kmeans(&points, k, 50, &mut rng);
            let inertia: f64 = points
                .iter()
                .zip(&assign)
                .map(|(p, &c)| {
                    p.iter()
                        .zip(&centroids[c])
                        .map(|(a, b)| (a - b).powi(2))
                        .sum::<f64>()
                })
                .sum();
            (inertia, assign)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("runs");
    let mut groups: Vec<Vec<usize>> = (0..k)
        .map(|c| (0..points.len()).filter(|&i| assign[i] == c).collect())
        .filter(|g: &Vec<usize>| !g.is_empty())
        .collect();
    loop {
        let centres: Vec<Vec<f64>> = groups.iter().map(|g| centroid(&points, g)).collect();
        let mut best = (0.0, 0, 0);
        for i in 0..groups.len() {
            for j in i + 1..groups.len() {
                let sim: f64 = centres[i].iter().zip(&centres[j]).map(|(a, b)| a * b).sum();
                if sim > best.0 {
                    best = (sim, i, j);
                }
            }
        }
        if best.0 < MERGE_SIMILARITY {
            break;
        }
        let absorbed = groups.remove(best.2);
        groups[best.1].extend(absorbed);
    }
    let mut final_assign = vec![0; points.len()];
    for (g, members) in groups.iter().enumerate() {
        for &m in members {
            final_assign[m] = g;
        }
    }
    let surface = surface_forms(answers);
    let mut themes: Vec<Theme> = groups
        .iter()
        .map(|members| {
            let c = centroid(&points, members);
            let mut weights: Vec<(usize, f64)> = c
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, w)| *w > 0.0)
                .collect();
            weights.sort_by(|a, b| b.1.total_cmp(&a.1));
            // Name: up to three terms, word pairs first, no word repeated.
            let terms: Vec<String> = weights
                .iter()
                .take(15)
                .filter_map(|(id, _)| tfidf.term(*id).map(str::to_string))
                .collect();
            let mut name: Vec<String> = Vec::new();
            for term in terms
                .iter()
                .filter(|t| t.contains(' '))
                .chain(terms.iter().filter(|t| !t.contains(' ')))
            {
                if name.len() < 3
                    && !name
                        .iter()
                        .any(|n| n.split(' ').any(|w| term.split(' ').any(|t| t == w)))
                {
                    name.push(term.clone());
                }
            }
            let named: Vec<String> = name
                .iter()
                .map(|t| surface.get(t).cloned().unwrap_or_else(|| t.clone()))
                .collect();
            let nearest = members
                .iter()
                .copied()
                .max_by(|&a, &b| {
                    let sim = |i: usize| points[i].iter().zip(&c).map(|(x, y)| x * y).sum::<f64>();
                    sim(a).total_cmp(&sim(b))
                })
                .unwrap_or(0);
            Theme {
                name: named.join(" · "),
                size: members.len(),
                example: answers[nearest].clone(),
                members: members.clone(),
            }
        })
        .collect();
    themes.sort_by_key(|t| std::cmp::Reverse(t.size));
    let silhouette = if groups.len() > 1 {
        silhouette(&points, &final_assign, groups.len())
    } else {
        0.0
    };
    Themes {
        started_with: k,
        themes,
        silhouette,
    }
}

// ---- synthetic survey answers ----------------------------------------------------------

/// Each theme: a name, things people talk about, and what they say about them. Answers combine one of
/// each, so a theme has dozens of wordings rather than a handful of fixed phrases.
pub const TRUE_THEMES: &[(&str, &[&str], &[&str])] = &[
    (
        "Giao hàng chậm",
        &[
            "giao hàng",
            "shipper",
            "thời gian giao hàng",
            "đơn hàng giao",
        ],
        &[
            "chậm quá",
            "trễ hẹn",
            "lâu, đợi cả tuần",
            "chậm hơn dự kiến",
            "gọi mãi không tới",
        ],
    ),
    (
        "Giá và phí ship",
        &["phí ship", "giá sản phẩm", "phí vận chuyển", "giá"],
        &[
            "đắt quá",
            "cao hơn chỗ khác",
            "nên giảm bớt",
            "hơi mắc so với chất lượng",
            "cao, nên miễn phí cho đơn nhỏ",
        ],
    ),
    (
        "Ứng dụng khó dùng",
        &[
            "ứng dụng",
            "app",
            "trang thanh toán trên app",
            "chức năng tìm kiếm trên ứng dụng",
        ],
        &[
            "hay bị lỗi",
            "chạy chậm, hay treo",
            "khó dùng",
            "đăng nhập mãi không được",
            "báo lỗi khi thanh toán",
        ],
    ),
    (
        "Nhân viên tư vấn tốt",
        &[
            "nhân viên",
            "bạn tư vấn",
            "nhân viên chăm sóc khách hàng",
            "tư vấn viên",
        ],
        &[
            "nhiệt tình",
            "dễ thương, tư vấn kỹ",
            "trả lời nhanh và nhiệt tình",
            "hỗ trợ đổi hàng rất tận tâm",
            "lịch sự, chu đáo",
        ],
    ),
    (
        "Thêm mẫu mã",
        &["mẫu mã", "màu sắc", "size", "lựa chọn sản phẩm"],
        &[
            "còn ít, nên thêm",
            "chưa đa dạng",
            "nên có thêm loại lớn",
            "ít quá để chọn",
            "nên cập nhật mẫu mới thường xuyên",
        ],
    ),
    (
        "Đóng gói, hàng vỡ",
        &["đóng gói", "hộp đựng", "khâu đóng gói", "lớp chống sốc"],
        &[
            "sơ sài nên hàng bị vỡ",
            "bị móp, không kỹ",
            "ẩu, hàng nhận về bị vỡ",
            "cần cẩn thận hơn",
            "mỏng quá, hàng bị trầy",
        ],
    ),
];

const OPENERS: &[&str] = &[
    "",
    "",
    "",
    "Mình thấy ",
    "Góp ý: ",
    "Nói chung ",
    "Lần này ",
];
const CLOSERS: &[&str] = &[
    "",
    "",
    ".",
    " ạ",
    ", mong shop cải thiện",
    ", cảm ơn shop",
    "!",
];

/// Answers with their true theme index; a fifth typed without accents.
pub fn generate(n: usize, seed: u64) -> Vec<(String, usize)> {
    let mut rng = Rng::new(seed);
    (0..n)
        .map(|_| {
            let t = rng.range(0, TRUE_THEMES.len() as i64) as usize;
            let (_, subjects, remarks) = TRUE_THEMES[t];
            let mut a = format!(
                "{}{} {}{}",
                rng.pick(OPENERS),
                rng.pick(subjects),
                rng.pick(remarks),
                rng.pick(CLOSERS)
            );
            if rng.chance(0.2) {
                a = text::fold(&a);
            }
            (a, t)
        })
        .collect()
}

/// Share of answers that sit in a theme whose majority shares their true theme.
pub fn purity(themes: &Themes, truth: &[usize]) -> f64 {
    let right: usize = themes
        .themes
        .iter()
        .map(|t| {
            let mut counts = vec![0; TRUE_THEMES.len()];
            for &m in &t.members {
                counts[truth[m]] += 1;
            }
            counts.into_iter().max().unwrap_or(0)
        })
        .sum();
    right as f64 / truth.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filler_words_are_dropped_and_pairs_kept() {
        let t = tokens("Mình thấy giao hàng chậm quá ạ");
        assert!(t.contains(&"giao hang".to_string()));
        assert!(!t.contains(&"minh".to_string()));
    }

    #[test]
    fn finds_the_themes_in_generated_answers() {
        let data = generate(240, 5);
        let answers: Vec<String> = data.iter().map(|(a, _)| a.clone()).collect();
        let truth: Vec<usize> = data.iter().map(|(_, t)| *t).collect();
        let themes = find_themes(&answers, 12, 1);
        assert!(
            (5..=8).contains(&themes.themes.len()),
            "{} themes",
            themes.themes.len()
        );
        assert!(
            purity(&themes, &truth) >= 0.85,
            "purity {}",
            purity(&themes, &truth)
        );
    }

    #[test]
    fn every_theme_has_a_name_and_an_example_from_it() {
        let data = generate(120, 6);
        let answers: Vec<String> = data.iter().map(|(a, _)| a.clone()).collect();
        let themes = find_themes(&answers, 8, 1);
        for t in &themes.themes {
            assert!(!t.name.is_empty());
            assert!(t.members.iter().any(|&m| answers[m] == t.example));
        }
    }
}
