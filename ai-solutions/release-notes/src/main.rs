use czai::cli::{self, Args};
use czai::llm::Llm;
use release_notes::{CHANGES, Change, Section, UNSEEN, all_at_once, markdown, notes};

fn make(llm: &dyn Llm, version: &str, changes: &[Change]) -> usize {
    let start = std::time::Instant::now();
    let list = notes(llm, changes).unwrap_or_else(|e| cli::fail(e));
    println!("{}", markdown(version, &list));
    let replaced = list.iter().filter(|n| n.replaced).count();
    println!(
        "{} changes, {replaced} sentences replaced by the title because they said more than the change, {:.0} s",
        list.len(),
        start.elapsed().as_secs_f64()
    );
    changes
        .iter()
        .filter(|c| {
            let is = list
                .iter()
                .find(|n| n.id == c.id)
                .expect("every change has a note")
                .section;
            if is != c.section {
                println!(
                    "  #{} {}: should be {:?}, is {is:?}",
                    c.id, c.title, c.section
                );
            }
            is == c.section
        })
        .count()
}

/// The usual way, and what is wrong with it.
fn compare(llm: &dyn Llm, changes: &[Change]) {
    let text = all_at_once(llm, changes).unwrap_or_else(|e| cli::fail(e));
    println!("All at once, as many people do it:\n\n{text}\n");
    let shown = |c: &Change| text.contains(&format!("#{}", c.id));
    let count = |f: &dyn Fn(&Change) -> bool| changes.iter().filter(|c| f(c)).count();
    println!(
        "Changes for customers left out: {}",
        count(&|c| c.section != Section::Internal && !shown(c))
    );
    println!(
        "Changes for developers shown to customers: {} of {}",
        count(&|c| c.section == Section::Internal && shown(c)),
        count(&|c| c.section == Section::Internal)
    );
    let headed = text
        .lines()
        .any(|l| l.to_lowercase().contains("have to change") && !l.contains('('));
    println!(
        "A section for what customers have to change: {}",
        if headed { "yes" } else { "no" }
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if !args.flag("--eval") {
        make(
            llm.as_ref(),
            "Version 5.2",
            if args.flag("--all") {
                &CHANGES
            } else {
                &CHANGES[..8]
            },
        );
        return;
    }
    let a = make(llm.as_ref(), "Version 5.2", &CHANGES);
    println!("In the right section: {a} of {}\n", CHANGES.len());
    let b = make(
        llm.as_ref(),
        "Version 5.3, written after the questions were finished",
        &UNSEEN,
    );
    println!("In the right section: {b} of {}\n", UNSEEN.len());
    compare(llm.as_ref(), &CHANGES);
}
