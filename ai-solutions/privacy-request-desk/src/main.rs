use czai::cli::{self, Args};
use czai::date::Date;
use czai::llm::Llm;
use privacy_request_desk::data::{MAILS, RECORDS, UNSEEN};
use privacy_request_desk::{
    Asks, Fate, Mail, Sure, by_name, deadline, fate, ids, protocol, read, redact, search,
};

const TODAY: &str = "2026-12-28";

fn handle(llm: &dyn Llm, from: &str, text: &str, as_json: bool) {
    let r = read(llm, from, text).unwrap_or_else(|e| cli::fail(e));
    let found = search(&RECORDS, &r);
    let today = Date::parse(TODAY).expect("a date");
    // Where the person lives decides, not what the e-mail says.
    let california = found
        .iter()
        .any(|f| RECORDS[f.record].text.contains("San Francisco"));
    let until = deadline(today, california);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&protocol(&RECORDS, &r, &found, until))
                .unwrap_or_default()
        );
        return;
    }
    println!("From {from}: {text}");
    println!("  asks for: {:?}", r.asks);
    if r.asks == Asks::Other {
        println!("  not about personal data: to customer service\n");
        return;
    }
    println!(
        "  answer by {}, with a reason by {}",
        until.answer, until.longest
    );
    let own: Vec<usize> = found
        .iter()
        .filter(|f| f.sure == Sure::Yes)
        .map(|f| f.record)
        .collect();
    for f in &found {
        let rec = &RECORDS[f.record];
        let what = match (f.sure, r.asks) {
            (Sure::AfterProof, _) => "only after proof that it is theirs".into(),
            (_, Asks::Delete) => match fate(rec, today) {
                Fate::Delete => "delete".into(),
                Fate::Lock(d) => format!("keep locked until {d}, tax law"),
            },
            (_, Asks::NoAds) if rec.system == "Newsletter" => "take off the list".into(),
            (_, Asks::NoAds) => "mark: no advertising".into(),
            (_, Asks::Correct) => "check and correct".into(),
            _ => redact(&RECORDS, &own, rec.text),
        };
        println!("  {} {} (by {}): {what}", rec.system, rec.id, f.why);
    }
    println!();
}

fn eval(llm: &dyn Llm, title: &str, mails: &[Mail]) {
    let (mut kind, mut exact, mut strangers, mut by_name_exact, mut by_name_strangers) =
        (0, 0, 0, 0, 0);
    for m in mails {
        let r = read(llm, m.from, m.text).unwrap_or_else(|e| cli::fail(e));
        if r.asks == m.asks {
            kind += 1;
        } else {
            println!("  read as {:?}, is {:?}: {}", r.asks, m.asks, m.text);
        }
        let found = search(&RECORDS, &r);
        let (sure, proof) = (
            ids(&RECORDS, &found, Sure::Yes),
            ids(&RECORDS, &found, Sure::AfterProof),
        );
        exact += usize::from(sure == m.sure && proof == m.proof);
        strangers += sure.iter().filter(|i| !m.sure.contains(i)).count();
        // The usual way: look for the name in every system.
        let name = if r.name.is_empty() {
            RECORDS
                .iter()
                .find(|x| x.email == m.from && !x.name.is_empty())
                .map_or("", |x| x.name)
        } else {
            &r.name
        };
        let mut plain: Vec<&str> = by_name(&RECORDS, name)
            .into_iter()
            .map(|i| RECORDS[i].id)
            .collect();
        plain.sort_unstable();
        by_name_exact += usize::from(plain == m.sure);
        by_name_strangers += plain.iter().filter(|i| !m.sure.contains(i)).count();
    }
    println!(
        "{title}: request understood {kind} of {}\n{}\n",
        mails.len(),
        cli::table(
            &["", "Exactly the right records", "Records of other people"],
            &[
                vec![
                    "following the links".into(),
                    format!("{exact} of {}", mails.len()),
                    strangers.to_string()
                ],
                vec![
                    "searching for the name".into(),
                    format!("{by_name_exact} of {}", mails.len()),
                    by_name_strangers.to_string()
                ],
            ]
        )
    );
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    if args.flag("--eval") {
        eval(llm.as_ref(), "Used while writing the question", &MAILS);
        eval(llm.as_ref(), "Written afterwards", &UNSEEN);
        return;
    }
    let own = args.positional().join(" ");
    let from = args
        .value("--from")
        .unwrap_or_else(|| "anna.keller@mail.example".into());
    if own.is_empty() {
        for m in &MAILS[..4] {
            handle(llm.as_ref(), m.from, m.text, args.flag("--json"));
        }
    } else {
        handle(llm.as_ref(), &from, &own, args.flag("--json"));
    }
}
