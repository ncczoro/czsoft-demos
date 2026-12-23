//! Keyword and vector search without a server: BM25 and TF-IDF with cosine similarity.
//!
//! Tokens are folded (see [`crate::text::words`]), so "giao hang" finds "giao hàng".
//! At scale, the same ideas run in tantivy (BM25) or a vector database.

use crate::text;
use std::collections::HashMap;

/// BM25 ranking over a fixed set of documents.
pub struct Bm25 {
    docs: Vec<HashMap<String, f64>>,
    lengths: Vec<f64>,
    df: HashMap<String, usize>,
    avg_len: f64,
    k1: f64,
    b: f64,
}

impl Bm25 {
    pub fn new<S: AsRef<str>>(documents: &[S]) -> Self {
        let mut docs = Vec::new();
        let mut lengths = Vec::new();
        let mut df: HashMap<String, usize> = HashMap::new();
        for doc in documents {
            let words = text::words(doc.as_ref());
            lengths.push(words.len() as f64);
            let mut tf: HashMap<String, f64> = HashMap::new();
            for w in words {
                *tf.entry(w).or_default() += 1.0;
            }
            for w in tf.keys() {
                *df.entry(w.clone()).or_default() += 1;
            }
            docs.push(tf);
        }
        let avg_len = if lengths.is_empty() {
            0.0
        } else {
            lengths.iter().sum::<f64>() / lengths.len() as f64
        };
        Bm25 {
            docs,
            lengths,
            df,
            avg_len,
            k1: 1.2,
            b: 0.75,
        }
    }

    /// Score of document `i` for `query`.
    pub fn score(&self, query: &str, i: usize) -> f64 {
        let n = self.docs.len() as f64;
        let mut score = 0.0;
        for term in text::words(query) {
            let Some(&df) = self.df.get(&term) else {
                continue;
            };
            let idf = ((n - df as f64 + 0.5) / (df as f64 + 0.5) + 1.0).ln();
            let tf = self.docs[i].get(&term).copied().unwrap_or(0.0);
            let norm = tf * (self.k1 + 1.0)
                / (tf
                    + self.k1 * (1.0 - self.b + self.b * self.lengths[i] / self.avg_len.max(1.0)));
            score += idf * norm;
        }
        score
    }

    /// The best `k` documents with a positive score, best first.
    pub fn search(&self, query: &str, k: usize) -> Vec<(usize, f64)> {
        let mut scored: Vec<(usize, f64)> = (0..self.docs.len())
            .map(|i| (i, self.score(query, i)))
            .filter(|(_, s)| *s > 0.0)
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        scored.truncate(k);
        scored
    }

    pub fn len(&self) -> usize {
        self.docs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }
}

/// A sparse vector: (term index, weight), sorted by index, unit length.
pub type Sparse = Vec<(usize, f64)>;

/// TF-IDF over a vocabulary learnt from a corpus of token lists.
pub struct TfIdf {
    vocab: HashMap<String, usize>,
    idf: Vec<f64>,
}

impl TfIdf {
    pub fn fit(docs: &[Vec<String>]) -> Self {
        let mut vocab: HashMap<String, usize> = HashMap::new();
        let mut df: Vec<usize> = Vec::new();
        for doc in docs {
            let mut seen = std::collections::HashSet::new();
            for token in doc {
                let next = vocab.len();
                let id = *vocab.entry(token.clone()).or_insert(next);
                if id == df.len() {
                    df.push(0);
                }
                if seen.insert(id) {
                    df[id] += 1;
                }
            }
        }
        let n = docs.len() as f64;
        let idf = df
            .iter()
            .map(|&d| ((1.0 + n) / (1.0 + d as f64)).ln() + 1.0)
            .collect();
        TfIdf { vocab, idf }
    }

    pub fn vocab_size(&self) -> usize {
        self.idf.len()
    }

    /// Unit-length TF-IDF vector; unknown tokens are ignored.
    pub fn vector(&self, tokens: &[String]) -> Sparse {
        let mut counts: HashMap<usize, f64> = HashMap::new();
        for token in tokens {
            if let Some(&id) = self.vocab.get(token) {
                *counts.entry(id).or_default() += 1.0;
            }
        }
        let mut v: Sparse = counts
            .into_iter()
            .map(|(id, tf)| (id, tf * self.idf[id]))
            .collect();
        v.sort_by_key(|(id, _)| *id);
        let norm = v.iter().map(|(_, w)| w * w).sum::<f64>().sqrt();
        if norm > 0.0 {
            for (_, w) in &mut v {
                *w /= norm;
            }
        }
        v
    }

    /// The term for an index, for explaining clusters.
    pub fn term(&self, id: usize) -> Option<&str> {
        self.vocab
            .iter()
            .find(|(_, i)| **i == id)
            .map(|(t, _)| t.as_str())
    }

    /// Dense copy of a sparse vector, for k-means.
    pub fn dense(&self, v: &Sparse) -> Vec<f64> {
        let mut out = vec![0.0; self.idf.len()];
        for &(id, w) in v {
            out[id] = w;
        }
        out
    }
}

/// Cosine similarity of two unit-length sparse vectors.
pub fn cosine(a: &Sparse, b: &Sparse) -> f64 {
    let (mut i, mut j, mut dot) = (0, 0, 0.0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                dot += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    dot
}

/// Reciprocal rank fusion of several rankings (lists of document ids, best first).
pub fn rrf(rankings: &[Vec<usize>], k: f64) -> Vec<(usize, f64)> {
    let mut scores: HashMap<usize, f64> = HashMap::new();
    for ranking in rankings {
        for (rank, &doc) in ranking.iter().enumerate() {
            *scores.entry(doc).or_default() += 1.0 / (k + rank as f64 + 1.0);
        }
    }
    let mut out: Vec<(usize, f64)> = scores.into_iter().collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bm25_finds_unaccented_queries() {
        let docs = [
            "Nhân viên được nghỉ phép 12 ngày mỗi năm.",
            "Giờ làm việc từ 8 giờ đến 17 giờ.",
            "Phép năm được cộng dồn tối đa 5 ngày.",
        ];
        let index = Bm25::new(&docs);
        let hits = index.search("nghi phep may ngay", 2);
        assert_eq!(hits[0].0, 0);
        assert!(index.search("bảo hiểm xe", 3).is_empty());
    }

    #[test]
    fn tfidf_cosine_prefers_shared_rare_words() {
        let docs: Vec<Vec<String>> = ["giao hang cham", "giao hang nhanh", "hang bi vo"]
            .iter()
            .map(|d| text::words(d))
            .collect();
        let model = TfIdf::fit(&docs);
        let a = model.vector(&text::words("giao hàng chậm quá"));
        assert!(cosine(&a, &model.vector(&docs[0])) > cosine(&a, &model.vector(&docs[2])));
        assert!((cosine(&a, &a) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rrf_rewards_agreement() {
        let fused = rrf(&[vec![1, 2, 3], vec![2, 1, 4]], 60.0);
        assert!(fused[0].0 == 1 || fused[0].0 == 2);
        assert_eq!(fused.last().unwrap().0, 4);
    }
}
