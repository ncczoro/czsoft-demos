use czai::cli::{self, Args};
use czai::llm::Llm;
use czai::text::sentences;
use job_ad_check::{ADS, Ad, Reason, UNSEEN, check, listed};

fn show(title: &str, text: &str, llm: &dyn Llm) -> job_ad_check::Checked {
    println!("{title}");
    let c = check(llm, text).unwrap_or_else(|e| cli::fail(e));
    if !c.pay {
        println!("  No pay range. In the EU applicants must get it before the interview.");
    }
    for (old, new) in &c.rewrites {
        println!("  - {old}");
        for f in c.flags.iter().filter(|f| f.sentence == *old) {
            match f.reason {
                Reason::Hidden => println!("      seen by the model: {}", f.word),
                r => println!(
                    "      \"{}\" {r}{}",
                    f.word,
                    if f.instead.is_empty() {
                        String::new()
                    } else {
                        format!("; better: {}", f.instead)
                    }
                ),
            }
        }
        println!(
            "  + {}",
            new.as_deref()
                .unwrap_or("(a person has to rewrite this or leave it out)")
        );
    }
    println!();
    c
}

fn eval(llm: &dyn Llm, title: &str, ads: &[Ad]) {
    let (mut bad, mut good, mut found, mut by_list, mut wrong, mut rewritten, mut flagged) =
        (0, 0, 0, 0, 0, 0, 0);
    for a in ads {
        let c = show(a.title, a.text, llm);
        for s in sentences(a.text) {
            let is_bad = a.bad.iter().any(|b| s.starts_with(b));
            let hit = c.flags.iter().any(|f| f.sentence == s);
            bad += usize::from(is_bad);
            good += usize::from(!is_bad);
            found += usize::from(is_bad && hit);
            by_list += usize::from(is_bad && !listed(&s).is_empty());
            wrong += usize::from(!is_bad && hit);
            if !is_bad && hit {
                let by = if c
                    .flags
                    .iter()
                    .any(|f| f.sentence == s && f.reason == Reason::Hidden)
                {
                    "model"
                } else {
                    "list"
                };
                println!("  FALSE ALARM ({by}): {s}");
            }
            if is_bad && !hit {
                println!("  MISSED: {s}");
            }
        }
        flagged += c.rewrites.len();
        rewritten += c.rewrites.iter().filter(|r| r.1.is_some()).count();
    }
    println!(
        "\n{title}: {found} of {bad} bad sentences found ({by_list} by the list alone), {wrong} of {good} good ones flagged, {rewritten} of {flagged} rewritten with all numbers and skills\n"
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        eval(llm.as_ref(), "Used while writing the question", &ADS);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    let own = args.positional();
    if let Some(f) = own.first() {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| own.join(" "));
        show("Your ad", &text, llm.as_ref());
        return;
    }
    for a in &ADS[..2] {
        show(a.title, a.text, llm.as_ref());
    }
}
