//! Turns merged changes into release notes that customers can read, without losing or inventing one.
//!
//! The program goes through the changes one by one, so none can be forgotten. For each, a language model
//! says who will notice it and writes one plain sentence. Code checks that every number and every name in
//! the sentence stands in the change. Breaking changes come first, in the developers' own words.

use czai::llm::{self, Error, Llm};
use czai::text::{fold, numbers_in};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
    Breaking,
    New,
    Fixed,
    /// For developers only: not in the notes, but counted and named.
    Internal,
}

pub struct Change {
    pub id: u32,
    pub title: &'static str,
    pub body: &'static str,
    /// What the team would have done.
    pub section: Section,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub id: u32,
    pub section: Section,
    pub text: String,
    /// The model's sentence said something the change does not; the title is shown instead.
    pub replaced: bool,
}

/// Signs of a breaking change that need no model: `feat!:`, "BREAKING CHANGE", or words that say so.
pub fn breaks(title: &str, body: &str) -> bool {
    let head = title.split(':').next().unwrap_or_default();
    let text = fold(&format!("{title}\n{body}"));
    (head.ends_with('!') && title.contains(':'))
        || [
            "breaking change",
            "no longer supported",
            "no longer accept",
            "must now",
            "drop support",
            "drops support",
            "has been removed",
            "is removed",
            "are removed",
            "incompatible",
        ]
        .iter()
        .any(|w| text.contains(w))
}

/// Prefixes that teams give to changes nobody outside will notice. No model needed either.
pub fn stays_inside(title: &str) -> bool {
    let Some((head, _)) = title.split_once(':') else {
        return false;
    };
    let kind = head.split('(').next().unwrap_or(head).trim();
    [
        "ci", "test", "tests", "chore", "build", "refactor", "docs", "style",
    ]
    .contains(&kind)
}

/// Names that must be spelled as in the change: `max_age`, `GET /orders`, `--json`, HTTP, iOS.
fn names(text: &str) -> Vec<String> {
    text.split_whitespace()
        .enumerate()
        .map(|(i, w)| {
            (
                i,
                w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '/' && c != '_'),
            )
        })
        .filter(|(i, w)| {
            let capitals = w.chars().filter(|c| c.is_uppercase()).count();
            let inner = w.chars().skip(1).any(char::is_uppercase);
            w.contains('_')
                || w.starts_with("--")
                || w.starts_with('/')
                || inner
                || (capitals > 0 && *i > 0)
        })
        .map(|(_, w)| w.trim_start_matches('/').to_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Whether the sentence stays with the facts of the change.
pub fn faithful(note: &str, change: &str) -> bool {
    let known: Vec<f64> = numbers_in(change);
    let source = change.to_lowercase();
    // Plurals and parts of hyphenated words are fine.
    numbers_in(note).iter().all(|n| known.contains(n))
        && names(note)
            .iter()
            .all(|w| source.contains(w.trim_end_matches('s')))
}

/// `fix(cart): keep the voucher (#812)` is `Keep the voucher`.
pub fn plain_title(title: &str) -> String {
    let rest = match title.split_once(": ") {
        Some((head, rest)) if head.len() < 24 && !head.contains(' ') => rest,
        _ => title,
    };
    let rest = rest
        .split(" (#")
        .next()
        .unwrap_or(rest)
        .trim_end_matches('.');
    let mut c = rest.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

const SYSTEM: &str = "You help to write release notes for the customers of a web shop software. \
You see one change at a time, written by developers. Say only what the change says.";

pub fn note(llm: &dyn Llm, c: &Change) -> Result<Note, Error> {
    if breaks(c.title, c.body) {
        // In the developers' own words. Asked for a friendly sentence, the model wrote "Nothing changes for customers".
        let text = format!("{}. {}", plain_title(c.title), c.body)
            .trim()
            .to_string();
        return Ok(Note {
            id: c.id,
            section: Section::Breaking,
            text,
            replaced: false,
        });
    }
    if stays_inside(c.title) {
        return Ok(Note {
            id: c.id,
            section: Section::Internal,
            text: plain_title(c.title),
            replaced: false,
        });
    }
    let change = format!("{}\n{}", c.title, c.body);
    let schema = json!({
        "type": "object",
        "properties": {
            "because": {"type": "string", "maxLength": 120},
            "kind": {"type": "string", "enum": ["new", "fixed", "internal"]},
            "sentence": {"type": "string", "maxLength": 170},
        },
        "required": ["because", "kind", "sentence"],
        "additionalProperties": false,
    });
    let user = format!(
        "Change:\n{change}\n\n\
         because: who will notice this change, customers or only our developers?\n\
         kind: \"new\" if customers can do something they could not do before, or it became faster or changed for them. \"fixed\" if something was wrong, lost, refused or shown badly before. \
         \"internal\" if only developers notice: tests, builds, refactoring, dependencies, comments.\n\
         sentence: one sentence for customers without technical words, about what they can do or what works again."
    );
    let (kind, text) = match llm::ask_json(llm, SYSTEM, &user, &schema) {
        Ok(v) => (
            v["kind"].as_str().unwrap_or("new").to_string(),
            v["sentence"]
                .as_str()
                .unwrap_or_default()
                .trim()
                .to_string(),
        ),
        // Not a reason to lose the change: it goes in with its own title.
        Err(Error::Invalid(_)) => ("new".into(), String::new()),
        Err(e) => return Err(e),
    };
    let section = match kind.as_str() {
        "internal" => Section::Internal,
        "fixed" => Section::Fixed,
        _ => Section::New,
    };
    let good = !text.is_empty() && faithful(&text, &change);
    Ok(Note {
        id: c.id,
        section,
        text: if good { text } else { plain_title(c.title) },
        replaced: !good,
    })
}

pub fn notes(llm: &dyn Llm, changes: &[Change]) -> Result<Vec<Note>, Error> {
    let mut out: Vec<Note> = changes
        .iter()
        .map(|c| note(llm, c))
        .collect::<Result<_, _>>()?;
    out.sort_by_key(|n| n.section);
    Ok(out)
}

pub fn markdown(version: &str, notes: &[Note]) -> String {
    let mut out = format!("# {version}\n");
    for (section, title) in [
        (Section::Breaking, "What you have to change"),
        (Section::New, "New"),
        (Section::Fixed, "Fixed"),
    ] {
        let list: Vec<&Note> = notes.iter().filter(|n| n.section == section).collect();
        if !list.is_empty() {
            out.push_str(&format!("\n## {title}\n\n"));
            for n in list {
                out.push_str(&format!("- {} (#{})\n", n.text, n.id));
            }
        }
    }
    let inside: Vec<String> = notes
        .iter()
        .filter(|n| n.section == Section::Internal)
        .map(|n| format!("#{}", n.id))
        .collect();
    if !inside.is_empty() {
        out.push_str(&format!(
            "\nNot shown to customers: {}\n",
            inside.join(", ")
        ));
    }
    out
}

/// The usual way: all changes at once, "write the release notes".
pub fn all_at_once(llm: &dyn Llm, changes: &[Change]) -> Result<String, Error> {
    let list: String = changes
        .iter()
        .map(|c| format!("#{} {}\n{}\n\n", c.id, c.title, c.body))
        .collect();
    llm::ask_text(
        llm,
        SYSTEM,
        &format!(
            "Write the release notes for customers from these changes, with the sections \"What you have to change\", \"New\" and \"Fixed\". End every line with the number of the change, like (#123). Leave out what only developers notice.\n\n{list}"
        ),
        llm::Effort::Low,
    )
}

const fn c(id: u32, section: Section, title: &'static str, body: &'static str) -> Change {
    Change {
        id,
        title,
        body,
        section,
    }
}

use Section::{Breaking, Fixed, Internal, New};

/// Invented changes to an invented shop software.
pub const CHANGES: [Change; 30] = [
    c(
        801,
        New,
        "feat(checkout): guest checkout",
        "Orders can be placed without an account. An account can still be created on the last page.",
    ),
    c(802, Internal, "chore: bump eslint from 9.1 to 9.4", ""),
    c(
        803,
        Fixed,
        "fix(cart): voucher lost after changing quantity",
        "The voucher code was dropped when a line changed. Keep it and recompute the discount.",
    ),
    c(
        804,
        Breaking,
        "feat(api)!: orders are paged",
        "GET /orders returns at most 100 orders per page. Clients have to follow the next link.",
    ),
    c(
        805,
        Internal,
        "refactor: split OrderService",
        "No change in behaviour.",
    ),
    c(
        806,
        New,
        "Export invoices as ZIP",
        "Up to 500 invoices of a month can be downloaded in one file from the invoice list.",
    ),
    c(
        807,
        Fixed,
        "fix(mail): umlauts in subject lines",
        "Order confirmations showed ? instead of ä, ö and ü in some mail programs.",
    ),
    c(
        808,
        Internal,
        "test: cover tax rounding",
        "Adds 40 cases for mixed tax rates.",
    ),
    c(
        809,
        Breaking,
        "Remove TLS 1.1",
        "Connections with TLS 1.0 and 1.1 are no longer accepted.",
    ),
    c(
        810,
        New,
        "perf(search): index product names",
        "Search on shops with 50,000 products takes 0.2 s instead of 1.9 s.",
    ),
    c(811, Internal, "docs: fix typo in contributing guide", ""),
    c(
        812,
        Fixed,
        "fix(tax): reverse charge for Northern Ireland",
        "Goods sold to businesses in Northern Ireland were charged with VAT.",
    ),
    c(
        813,
        New,
        "feat(login): sign in with a passkey",
        "Customers can store a passkey in their account settings. Passwords keep working.",
    ),
    c(
        814,
        Internal,
        "ci: run tests on 4 machines",
        "Build time down from 21 to 7 minutes.",
    ),
    c(
        815,
        Fixed,
        "Stock was reserved twice",
        "When a payment was repeated within 30 seconds the stock was reserved for both attempts.",
    ),
    c(
        816,
        New,
        "feat(returns): photo upload",
        "Up to 3 photos can be added to a return request.",
    ),
    c(
        817,
        Breaking,
        "Rename webhook field total to total_gross",
        "The webhook order.paid sends total_gross. The field total is removed.",
    ),
    c(818, Internal, "Update copyright year in file headers", ""),
    c(
        819,
        Fixed,
        "fix(pdf): long product names cut off",
        "Names over 60 characters now wrap to the next line on invoices.",
    ),
    c(
        820,
        New,
        "Dark mode for the back office",
        "Follows the setting of the device; can be changed in the profile.",
    ),
    c(
        821,
        Internal,
        "chore(db): add index on orders.created_at",
        "Preparation for the new report, not used yet.",
    ),
    c(
        822,
        Fixed,
        "Wrong time zone in delivery window",
        "Shops in Portugal saw delivery windows one hour late.",
    ),
    c(
        823,
        New,
        "feat(report): sales by country",
        "New report with sales, returns and tax by country, as table and CSV.",
    ),
    c(
        824,
        Internal,
        "Extract PriceFormatter",
        "Moves code out of the template. Output is the same.",
    ),
    c(
        825,
        Breaking,
        "Minimum PHP version is 8.3",
        "Plugins must now run on PHP 8.3. Version 8.1 is no longer supported.",
    ),
    c(
        826,
        Fixed,
        "fix(import): empty lines in CSV",
        "The import stopped at the first empty line. Empty lines are skipped now.",
    ),
    c(
        827,
        New,
        "Remind customers of forgotten baskets",
        "One mail after 24 hours, only to customers who agreed to mails. Off by default.",
    ),
    c(828, Internal, "Silence deprecation warning in tests", ""),
    c(
        829,
        Fixed,
        "Address form rejected Irish postcodes",
        "Eircodes such as D02 AF30 are accepted.",
    ),
    c(
        830,
        New,
        "Keyboard shortcuts in the order list",
        "Press ? to see them all.",
    ),
];

/// Written after the questions to the model were finished, never used to change them.
pub const UNSEEN: [Change; 14] = [
    c(
        901,
        New,
        "feat(shipping): pick-up points",
        "Customers can choose one of 1,200 pick-up points on a map.",
    ),
    c(
        902,
        Fixed,
        "Discount shown twice in the basket",
        "The total was right, only the display was wrong.",
    ),
    c(903, Internal, "chore: move CI cache to another region", ""),
    c(
        904,
        Breaking,
        "feat(api)!: dates in UTC",
        "All dates in the API end in Z. Clients that expect local time must now convert them.",
    ),
    c(
        905,
        New,
        "Merge two customer accounts",
        "Staff can merge duplicate accounts. Orders and addresses are kept.",
    ),
    c(
        906,
        Fixed,
        "fix(refund): rounding",
        "Refunds of three equal parts were one cent too low.",
    ),
    c(
        907,
        Internal,
        "Replace moment with date-fns in the build scripts",
        "",
    ),
    c(
        908,
        Fixed,
        "Password mail went to spam",
        "The sender address now matches the domain of the shop.",
    ),
    c(
        909,
        New,
        "feat(stock): warning before a product runs out",
        "A mail goes out when stock falls below a number you set. The default is 5.",
    ),
    c(
        910,
        Internal,
        "test: remove flaky wait in checkout test",
        "",
    ),
    c(
        911,
        Breaking,
        "Old theme \"Classic\" has been removed",
        "Shops that use Classic switch to Studio on 1 March.",
    ),
    c(
        912,
        Fixed,
        "fix(search): accents",
        "Searching for cafe did not find café.",
    ),
    c(
        913,
        New,
        "perf(images): smaller product pictures",
        "Pages load about 40% less data on phones.",
    ),
    c(
        914,
        Internal,
        "Rename variable in TaxService",
        "No change in behaviour.",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn answer(kind: &str, sentence: &str) -> serde_json::Value {
        json!({"because": "", "kind": kind, "sentence": sentence})
    }

    #[test]
    fn breaking_changes_are_found_without_a_model() {
        let found: Vec<u32> = CHANGES
            .iter()
            .filter(|c| breaks(c.title, c.body))
            .map(|c| c.id)
            .collect();
        assert_eq!(found, [804, 809, 817, 825]);
        let found: Vec<u32> = UNSEEN
            .iter()
            .filter(|c| breaks(c.title, c.body))
            .map(|c| c.id)
            .collect();
        assert_eq!(found, [904, 911]);
    }

    #[test]
    fn a_breaking_change_is_told_in_the_words_of_the_developers() {
        // The model is not even asked, so it cannot talk the change away.
        let n = note(&Scripted::new(), &CHANGES[3]).unwrap();
        assert_eq!(
            (n.section, n.text.as_str()),
            (
                Section::Breaking,
                "Orders are paged. GET /orders returns at most 100 orders per page. Clients have to follow the next link."
            )
        );
    }

    #[test]
    fn invented_numbers_and_names_do_not_reach_the_customer() {
        let c = &CHANGES[9];
        for bad in [
            "Search is 20 times faster.",
            "Search now uses Elasticsearch.",
        ] {
            let n = note(&Scripted::new().json(answer("new", bad)), c).unwrap();
            assert!(n.replaced && n.text == "Index product names", "{bad}");
        }
        let good = "Search in shops with 50,000 products takes 0.2 s instead of 1.9 s.";
        assert_eq!(
            note(&Scripted::new().json(answer("new", good)), c)
                .unwrap()
                .text,
            good
        );
    }

    #[test]
    fn every_change_is_accounted_for() {
        let mut llm = Scripted::new();
        for i in 0..CHANGES.len() - 4 {
            llm = llm.json(answer(["new", "fixed", "internal"][i % 3], "It works."));
        }
        let text = markdown("5.2", &notes(&llm, &CHANGES).unwrap());
        assert!(
            CHANGES
                .iter()
                .all(|c| text.matches(&format!("#{}", c.id)).count() == 1)
        );
    }

    #[test]
    fn some_prefixes_stay_inside() {
        for t in [
            "ci: run tests on 4 machines",
            "chore(deps): bump eslint",
            "test: wait less",
        ] {
            assert!(stays_inside(t), "{t}");
        }
        for t in [
            "feat(ci): show builds to customers",
            "Test drive for bicycles",
            "fix: ci badge",
        ] {
            assert!(!stays_inside(t), "{t}");
        }
        // The model is not asked: the script has no answers.
        let c = c(
            1,
            Internal,
            "ci: run tests on 4 machines",
            "Down to 7 minutes.",
        );
        assert_eq!(note(&Scripted::new(), &c).unwrap().section, Internal);
    }

    #[test]
    fn titles_lose_their_prefix() {
        assert_eq!(
            plain_title("fix(cart): voucher lost after changing quantity (#803)"),
            "Voucher lost after changing quantity"
        );
        assert_eq!(
            plain_title("Export invoices as ZIP"),
            "Export invoices as ZIP"
        );
    }
}
