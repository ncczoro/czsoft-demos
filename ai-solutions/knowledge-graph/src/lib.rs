//! Answers questions whose parts stand in different documents: who is hit if this plant stops?
//!
//! A language model lists the names in each note. Code pairs up names that stand in one sentence, and the
//! model says for each pair whether the sentence connects them. The facts become a graph, and code walks
//! it. For a question the model only names the starting point and the kind of thing asked for; the
//! answer and the way to it come from the graph.

use czai::llm::{self, Error, Llm};
use czai::search::Bm25;
use czai::text::{contains_quote, fold, sentences, similarity};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Things in the graph, ordered from the source to the customer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Country,
    Company,
    Plant,
    Part,
    Product,
    Customer,
}

const KINDS: [(&str, Kind); 6] = [
    ("country", Kind::Country),
    ("company", Kind::Company),
    ("plant", Kind::Plant),
    ("part", Kind::Part),
    ("product", Kind::Product),
    ("customer", Kind::Customer),
];

/// The facts the graph knows: what stands first and second, and which of the two lies nearer to the
/// source.
struct Relation {
    name: &'static str,
    says: &'static str,
    first: Kind,
    second: Kind,
    first_is_source: bool,
}

const RELATIONS: [Relation; 5] = [
    Relation {
        name: "plant_is_in_country",
        says: "{first} is in {second}",
        first: Kind::Plant,
        second: Kind::Country,
        first_is_source: false,
    },
    Relation {
        name: "company_runs_plant",
        says: "{first} runs {second}",
        first: Kind::Company,
        second: Kind::Plant,
        first_is_source: true,
    },
    Relation {
        name: "part_is_made_at_plant",
        says: "{first} is made at {second}",
        first: Kind::Part,
        second: Kind::Plant,
        first_is_source: false,
    },
    Relation {
        name: "part_is_used_in_product",
        says: "{first} is used in {second}",
        first: Kind::Part,
        second: Kind::Product,
        first_is_source: true,
    },
    Relation {
        name: "customer_buys_product",
        says: "{first} buys {second}",
        first: Kind::Customer,
        second: Kind::Product,
        first_is_source: false,
    },
];

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub relation: &'static str,
    pub first: String,
    pub second: String,
    pub note: usize,
    pub proof: String,
}

const NAMES: &str = "You list the names in a note from the files of a manufacturer, sorted by what they are. countries. companies: \
firms that run a plant. plants: places where parts are made, with the word plant, as in \"Lyon plant\". parts: components such as a motor \
or a battery. products: finished goods the manufacturer sells. customers: who buys the products. Copy each name as it stands in the \
note, without \"the\". A list with nothing in it stays empty.";

const LISTS: [(&str, Kind); 6] = [
    ("companies", Kind::Company),
    ("countries", Kind::Country),
    ("customers", Kind::Customer),
    ("parts", Kind::Part),
    ("plants", Kind::Plant),
    ("products", Kind::Product),
];

/// The names in all notes, each with the kind most notes give it.
pub fn names(llm: &dyn Llm, notes: &[&str]) -> Result<Vec<(Kind, String)>, Error> {
    let list = json!({"type": "array", "items": {"type": "string"}});
    let properties: serde_json::Map<String, Value> = LISTS
        .iter()
        .map(|(n, _)| (n.to_string(), list.clone()))
        .collect();
    let required: Vec<&str> = LISTS.iter().map(|(n, _)| *n).collect();
    let schema = json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
    let mut votes: BTreeMap<String, (String, BTreeMap<Kind, usize>)> = BTreeMap::new();
    for note in notes {
        let v = llm::ask_json(llm, NAMES, note, &schema)?;
        for (field, kind) in LISTS {
            for n in v[field]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                let n = n
                    .trim()
                    .trim_start_matches("the ")
                    .trim_start_matches("The ");
                // A name must stand in the note, and "we" or "it" is none.
                if n.chars().count() > 3 && contains_quote(note, n) {
                    let entry = votes
                        .entry(fold(n))
                        .or_insert((n.to_string(), BTreeMap::new()));
                    *entry.1.entry(kind).or_default() += 1;
                }
            }
        }
    }
    Ok(votes
        .into_values()
        .filter_map(|(name, kinds)| Some((*kinds.iter().max_by_key(|(_, n)| **n)?.0, name)))
        .collect())
}

/// Two names in one sentence that could belong together.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub fact: Fact,
    pub statement: String,
}

/// Code finds the pairs, so none is forgotten. A name inside a longer one ("Porto" in "Porto plant") does
/// not count.
pub fn pairs(notes: &[&str], names: &[(Kind, String)]) -> Vec<Pair> {
    let mut sorted: Vec<&(Kind, String)> = names.iter().collect();
    sorted.sort_by_key(|(_, n)| std::cmp::Reverse(n.len()));
    let mut out: Vec<Pair> = Vec::new();
    for (note, text) in notes.iter().enumerate() {
        for sentence in sentences(text) {
            let mut rest = fold(&sentence);
            let mut here = Vec::new();
            for (kind, name) in &sorted {
                let n = fold(name);
                if rest.contains(&n) {
                    rest = rest.replace(&n, "|");
                    here.push((*kind, name));
                }
            }
            for r in &RELATIONS {
                for (_, first) in here.iter().filter(|(k, _)| *k == r.first) {
                    for (_, second) in here.iter().filter(|(k, _)| *k == r.second) {
                        let fact = Fact {
                            relation: r.name,
                            first: first.to_string(),
                            second: second.to_string(),
                            note,
                            proof: sentence.trim().to_string(),
                        };
                        let statement =
                            r.says.replace("{first}", first).replace("{second}", second);
                        out.push(Pair { fact, statement });
                    }
                }
            }
        }
    }
    out
}

const CONFIRM: &str = "You get a sentence and a statement. Is the statement true according to the sentence, today? If the sentence \
denies it, only thinks about it, or says it is over: no.";

/// The facts: every pair the model confirms.
pub fn facts(llm: &dyn Llm, notes: &[&str], names: &[(Kind, String)]) -> Result<Vec<Fact>, Error> {
    let schema = json!({
        "type": "object",
        "properties": {"answer": {"type": "string", "enum": ["yes", "no"]}},
        "required": ["answer"],
        "additionalProperties": false
    });
    let mut out = Vec::new();
    for p in pairs(notes, names) {
        let text = format!("Sentence: {}\nStatement: {}.", p.fact.proof, p.statement);
        if llm::ask_json(llm, CONFIRM, &text, &schema)?["answer"] == "yes" {
            out.push(p.fact);
        }
    }
    Ok(out)
}

#[derive(Default)]
pub struct Graph {
    names: Vec<(Kind, String)>,
    /// From the source towards the customer, with the note that says so.
    down: BTreeMap<usize, BTreeMap<usize, usize>>,
    up: BTreeMap<usize, BTreeMap<usize, usize>>,
}

/// "Nordwind GmbH" and "nordwind" are one company; "Porto plant" and "plant in Porto" one plant.
fn key(name: &str) -> String {
    let drop = [
        "the", "gmbh", "ltd", "inc", "ag", "sa", "plant", "factory", "works", "in", "at", "of",
    ];
    let mut w: Vec<String> = fold(name)
        .replace(['.', ','], " ")
        .split_whitespace()
        .filter(|w| !drop.contains(w))
        .map(Into::into)
        .collect();
    w.sort_unstable();
    w.join(" ")
}

impl Graph {
    fn node(&mut self, kind: Kind, name: &str) -> usize {
        let k = key(name);
        if let Some(i) = self
            .names
            .iter()
            .position(|(q, n)| *q == kind && key(n) == k)
        {
            return i;
        }
        self.names.push((kind, name.into()));
        self.names.len() - 1
    }

    pub fn build(facts: &[Fact]) -> Self {
        let mut g = Self::default();
        for f in facts {
            let Some(r) = RELATIONS.iter().find(|r| r.name == f.relation) else {
                continue;
            };
            let (a, b) = (g.node(r.first, &f.first), g.node(r.second, &f.second));
            let (source, target) = if r.first_is_source { (a, b) } else { (b, a) };
            g.down
                .entry(source)
                .or_default()
                .entry(target)
                .or_insert(f.note);
            g.up.entry(target)
                .or_default()
                .entry(source)
                .or_insert(f.note);
        }
        g
    }

    pub fn names(&self) -> Vec<&str> {
        self.names.iter().map(|(_, n)| n.as_str()).collect()
    }

    /// The node a name means, allowing small differences in spelling.
    fn find(&self, name: &str) -> Option<usize> {
        let k = key(name);
        let best = (0..self.names.len()).max_by(|a, b| {
            similarity(&k, &key(&self.names[*a].1))
                .total_cmp(&similarity(&k, &key(&self.names[*b].1)))
        })?;
        (similarity(&k, &key(&self.names[best].1)) >= 0.8).then_some(best)
    }

    /// Everything of kind `wanted` connected to `start`, each with the way there and its notes.
    pub fn reach(&self, start: &str, wanted: Kind) -> Vec<Answer> {
        let Some(from) = self.find(start) else {
            return vec![];
        };
        // The order of kinds says which way to walk: downstream to customers, upstream to sources.
        let edges = if wanted > self.names[from].0 {
            &self.down
        } else {
            &self.up
        };
        let mut before: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
        let mut queue = VecDeque::from([from]);
        let mut out = Vec::new();
        while let Some(at) = queue.pop_front() {
            for (next, note) in edges.get(&at).into_iter().flatten() {
                if *next == from || before.contains_key(next) {
                    continue;
                }
                before.insert(*next, (at, *note));
                if self.names[*next].0 == wanted {
                    let (mut path, mut notes, mut x) =
                        (vec![self.names[*next].1.clone()], vec![*note], at);
                    while x != from {
                        path.push(self.names[x].1.clone());
                        let (b, n) = before[&x];
                        notes.push(n);
                        x = b;
                    }
                    path.push(self.names[from].1.clone());
                    path.reverse();
                    notes.reverse();
                    out.push(Answer {
                        name: self.names[*next].1.clone(),
                        path,
                        notes,
                    });
                }
                queue.push_back(*next);
            }
        }
        out
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub name: String,
    pub path: Vec<String>,
    /// The note behind each step of the path.
    pub notes: Vec<usize>,
}

const ASK: &str = "A question about a supply chain is answered by walking a graph: countries and companies have plants, plants make \
parts, parts go into products, customers buy products. Give start: the one name in the question the walk begins at, chosen from the \
list, and wanted: the kind of thing the question asks for. Examples: \"Who is affected if Nova stops producing?\" start Nova, wanted \
customer. \"In which countries are parts of the T5 made?\" start T5, wanted country.";

pub fn ask(llm: &dyn Llm, g: &Graph, question: &str) -> Result<Vec<Answer>, Error> {
    let kinds: Vec<&str> = KINDS.iter().map(|(n, _)| *n).collect();
    let schema = json!({
        "type": "object",
        "properties": {"start": {"type": "string", "enum": g.names()}, "wanted": {"type": "string", "enum": kinds}},
        "required": ["start", "wanted"],
        "additionalProperties": false
    });
    let v = llm::ask_json(llm, ASK, question, &schema)?;
    let wanted = KINDS
        .iter()
        .find(|(n, _)| v["wanted"] == *n)
        .map_or(Kind::Customer, |(_, k)| *k);
    Ok(g.reach(v["start"].as_str().unwrap_or_default(), wanted))
}

/// The usual way, for comparison: search the notes, let the model read the best ones and answer.
pub fn ask_with_search(
    llm: &dyn Llm,
    notes: &[&str],
    question: &str,
    k: usize,
) -> Result<Vec<String>, Error> {
    let found = Bm25::new(notes).search(question, k);
    let text: String = found
        .iter()
        .map(|(i, _)| format!("- {}\n", notes[*i]))
        .collect();
    let schema = json!({
        "type": "object",
        "properties": {"names": {"type": "array", "items": {"type": "string"}}},
        "required": ["names"],
        "additionalProperties": false
    });
    let system = "Answer the question from the notes with a list of names, nothing else. If the notes do not say, give an empty list.";
    let v: Value = llm::ask_json(
        llm,
        system,
        &format!("Notes:\n{text}\nQuestion: {question}"),
        &schema,
    )?;
    Ok(v["names"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str())
        .map(Into::into)
        .collect())
}

pub fn same(found: &[String], truth: &[&str]) -> bool {
    let set = |v: Vec<String>| v.into_iter().collect::<BTreeSet<_>>();
    set(found.iter().map(|n| key(n)).collect()) == set(truth.iter().map(|n| key(n)).collect())
}

/// Invented notes from the files of an invented bicycle maker.
pub const NOTES: [&str; 18] = [
    "Visit report: the Porto plant is in Portugal, forty minutes from the airport. Clean, two shifts.",
    "Kestrel Motion runs the Porto plant and wants to expand it.",
    "The M2 motor is made at the Porto plant. Lead time six weeks.",
    "Our frames: the alloy frame is made at the Tainan plant.",
    "The Tainan plant is in Taiwan. Formosa Frames runs the Tainan plant.",
    "Both the City One and the Trail Pro use the alloy frame.",
    "The M2 motor is used in the City One and in the Cargo Max.",
    "The S9 battery is made at the Gyor plant, which is in Hungary.",
    "Voltara runs the Gyor plant. They also ran a site in Austria until 2024, now closed.",
    "The S9 battery is used in the City One. For the Cargo Max we use the L4 battery.",
    "The L4 battery is made at the Porto plant as well, on the new line.",
    "Order book: Hansa Rentals buys the Cargo Max. They thought about the City One but decided against it.",
    "Blue Lane Couriers buys the Cargo Max and, since spring, the City One.",
    "Velo Mundo buys the Trail Pro.",
    "The disc brake is made at the Osaka plant. The Osaka plant is in Japan.",
    "The disc brake is used in the Trail Pro.",
    "Kaze Components runs the Osaka plant; we are a small customer for them.",
    "City of Example buys the City One for its staff. Delivery in May.",
];

pub struct Question {
    pub text: &'static str,
    pub answer: &'static [&'static str],
    /// How many facts have to be joined.
    pub steps: usize,
}

pub const QUESTIONS: [Question; 12] = [
    Question {
        text: "Who runs the Gyor plant?",
        answer: &["Voltara"],
        steps: 1,
    },
    Question {
        text: "Which products use the alloy frame?",
        answer: &["City One", "Trail Pro"],
        steps: 1,
    },
    Question {
        text: "Who buys the City One?",
        answer: &["Blue Lane Couriers", "City of Example"],
        steps: 1,
    },
    Question {
        text: "In which country is the disc brake made?",
        answer: &["Japan"],
        steps: 2,
    },
    Question {
        text: "Which customers have a product with the S9 battery?",
        answer: &["Blue Lane Couriers", "City of Example"],
        steps: 2,
    },
    Question {
        text: "Which products are affected if the Porto plant stops?",
        answer: &["City One", "Cargo Max"],
        steps: 2,
    },
    Question {
        text: "Which customers do we have to call if the Porto plant stops?",
        answer: &["Hansa Rentals", "Blue Lane Couriers", "City of Example"],
        steps: 3,
    },
    Question {
        text: "Which customers depend on Formosa Frames?",
        answer: &["Blue Lane Couriers", "City of Example", "Velo Mundo"],
        steps: 4,
    },
    Question {
        text: "In which countries are the parts of the City One made?",
        answer: &["Portugal", "Taiwan", "Hungary"],
        steps: 3,
    },
    Question {
        text: "Which companies are behind the parts of the Trail Pro?",
        answer: &["Formosa Frames", "Kaze Components"],
        steps: 3,
    },
    Question {
        text: "A strike closes all plants in Hungary. Which products can we not build?",
        answer: &["City One"],
        steps: 3,
    },
    Question {
        text: "Which customers would feel an earthquake in Japan?",
        answer: &["Velo Mundo"],
        steps: 4,
    },
];

/// The facts a person writes down from NOTES.
pub fn by_hand() -> Vec<Fact> {
    let f = |note: usize, relation: &'static str, first: &str, second: &str| Fact {
        relation,
        first: first.into(),
        second: second.into(),
        note,
        proof: String::new(),
    };
    vec![
        f(0, "plant_is_in_country", "Porto plant", "Portugal"),
        f(1, "company_runs_plant", "Kestrel Motion", "Porto plant"),
        f(2, "part_is_made_at_plant", "M2 motor", "Porto plant"),
        f(3, "part_is_made_at_plant", "alloy frame", "Tainan plant"),
        f(4, "plant_is_in_country", "Tainan plant", "Taiwan"),
        f(4, "company_runs_plant", "Formosa Frames", "Tainan plant"),
        f(5, "part_is_used_in_product", "alloy frame", "City One"),
        f(5, "part_is_used_in_product", "alloy frame", "Trail Pro"),
        f(6, "part_is_used_in_product", "M2 motor", "City One"),
        f(6, "part_is_used_in_product", "M2 motor", "Cargo Max"),
        f(7, "part_is_made_at_plant", "S9 battery", "Gyor plant"),
        f(7, "plant_is_in_country", "Gyor plant", "Hungary"),
        f(8, "company_runs_plant", "Voltara", "Gyor plant"),
        f(9, "part_is_used_in_product", "S9 battery", "City One"),
        f(9, "part_is_used_in_product", "L4 battery", "Cargo Max"),
        f(10, "part_is_made_at_plant", "L4 battery", "Porto plant"),
        f(11, "customer_buys_product", "Hansa Rentals", "Cargo Max"),
        f(
            12,
            "customer_buys_product",
            "Blue Lane Couriers",
            "Cargo Max",
        ),
        f(
            12,
            "customer_buys_product",
            "Blue Lane Couriers",
            "City One",
        ),
        f(13, "customer_buys_product", "Velo Mundo", "Trail Pro"),
        f(14, "part_is_made_at_plant", "disc brake", "Osaka plant"),
        f(14, "plant_is_in_country", "Osaka plant", "Japan"),
        f(15, "part_is_used_in_product", "disc brake", "Trail Pro"),
        f(16, "company_runs_plant", "Kaze Components", "Osaka plant"),
        f(17, "customer_buys_product", "City of Example", "City One"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn the_graph_answers_every_question_from_the_facts_written_by_hand() {
        let g = Graph::build(&by_hand());
        let asked = [
            ("Gyor plant", Kind::Company),
            ("alloy frame", Kind::Product),
            ("City One", Kind::Customer),
            ("disc brake", Kind::Country),
            ("S9 battery", Kind::Customer),
            ("Porto plant", Kind::Product),
            ("Porto plant", Kind::Customer),
            ("Formosa Frames", Kind::Customer),
            ("City One", Kind::Country),
            ("Trail Pro", Kind::Company),
            ("Hungary", Kind::Product),
            ("Japan", Kind::Customer),
        ];
        for ((start, wanted), q) in asked.into_iter().zip(&QUESTIONS) {
            let found: Vec<String> = g.reach(start, wanted).into_iter().map(|a| a.name).collect();
            assert!(same(&found, q.answer), "{}: {found:?}", q.text);
        }
    }

    #[test]
    fn every_step_of_a_path_names_its_note() {
        let g = Graph::build(&by_hand());
        let a = &g.reach("Japan", Kind::Customer)[0];
        assert_eq!(
            a.path,
            [
                "Japan",
                "Osaka plant",
                "disc brake",
                "Trail Pro",
                "Velo Mundo"
            ]
        );
        assert_eq!(a.notes, [14, 14, 15, 13]);
    }

    /// Every name of the notes with its kind, as a perfect model would list them.
    fn all_names() -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        for f in by_hand() {
            let r = RELATIONS.iter().find(|r| r.name == f.relation).unwrap();
            out.push((r.first, f.first));
            out.push((r.second, f.second));
        }
        out.sort();
        out.dedup();
        out
    }

    #[test]
    fn code_finds_every_true_pair() {
        let pairs = pairs(&NOTES, &all_names());
        for f in by_hand() {
            assert!(
                pairs
                    .iter()
                    .any(|p| (p.fact.relation, &p.fact.first, &p.fact.second)
                        == (f.relation, &f.first, &f.second)),
                "{f:?}"
            );
        }
        // The site in Austria stands in a sentence without a plant's name.
        assert!(pairs.len() <= by_hand().len() + 3, "{}", pairs.len());
    }

    #[test]
    fn invented_names_are_dropped_and_kinds_put_to_the_vote() {
        let empty = json!([]);
        let v = |plants: Value, countries: Value| json!({"companies": empty, "countries": countries, "customers": empty, "parts": empty, "plants": plants, "products": empty});
        let llm = Scripted::new()
            .json(v(
                json!(["Porto plant", "Lisbon plant"]),
                json!(["Portugal"]),
            ))
            .json(v(json!(["the Porto plant"]), json!([])))
            .json(v(json!([]), json!(["Porto plant"])));
        let n = names(&llm, &NOTES[..3]).unwrap();
        assert_eq!(
            n,
            [
                (Kind::Plant, "Porto plant".to_string()),
                (Kind::Country, "Portugal".to_string())
            ]
        );
        let yes = Scripted::new().json(json!({"answer": "yes"}));
        assert_eq!(facts(&yes, &NOTES[..1], &n).unwrap().len(), 1);
        let no = Scripted::new().json(json!({"answer": "no"}));
        assert!(facts(&no, &NOTES[..1], &n).unwrap().is_empty());
    }

    #[test]
    fn spellings_of_one_name_are_joined() {
        assert_eq!(key("the plant in Porto"), key("Porto plant"));
        assert_eq!(key("Nordwind GmbH"), key("NORDWIND"));
        let g = Graph::build(&by_hand());
        assert_eq!(g.reach("Kestrel Motoin", Kind::Customer).len(), 3);
        assert!(g.reach("Unknown Inc", Kind::Customer).is_empty());
    }
}
