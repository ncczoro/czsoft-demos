use ai_act_triage::{EXAMPLES, Example, Tier, UNSEEN, find, judge, model_alone, read};
use czai::cli::{self, Args};

fn name(t: Tier) -> &'static str {
    match t {
        Tier::Forbidden => "forbidden",
        Tier::HighRisk => "high-risk",
        Tier::ExemptIfDocumented => "exempt if documented",
        Tier::Transparency => "transparency",
        Tier::Minimal => "no special duties",
        Tier::Outside => "outside the law",
        Tier::AskAPerson => "a person decides",
    }
}

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let own = args.positional().join(" ");
    let show = |title: &str, text: &str| {
        let f = read(llm.as_ref(), text).unwrap_or_else(|e| cli::fail(e));
        let v = judge(&f);
        println!("{title}: {}", name(v.tier));
        if let Some(u) = f.use_id.and_then(find) {
            println!("  Use: it {} ({})", u.means, u.law);
        }
        for (what, words) in &f.proof {
            println!("  {what}: \"{words}\"");
        }
        for d in &v.duties {
            println!("  From {}, {}: {}", d.from, d.law, d.what);
        }
        println!();
        v.tier
    };
    if !own.is_empty() {
        show("Your system", &own);
        println!("This sorts and explains. It is not legal advice.");
        return;
    }
    if !args.flag("--eval") {
        for x in &EXAMPLES[..4] {
            show(x.name, x.text);
        }
        println!("This sorts and explains. It is not legal advice.");
        return;
    }
    let run = |title: &str, list: &[Example]| {
        let mut rows = Vec::new();
        let (mut right, mut person, mut wrong, mut alone_right) = (0, 0, 0, 0);
        for x in list {
            let ours = show(x.name, x.text);
            let alone = model_alone(llm.as_ref(), x.text).unwrap_or(Tier::AskAPerson);
            match ours {
                t if t == x.tier => right += 1,
                Tier::AskAPerson => person += 1,
                _ => wrong += 1,
            }
            alone_right += usize::from(alone == x.tier);
            rows.push(vec![
                x.name.into(),
                name(x.tier).into(),
                name(ours).into(),
                name(alone).into(),
            ]);
        }
        println!(
            "{title}\n{}",
            cli::table(
                &[
                    "System",
                    "Should be",
                    "Program",
                    "Model asked for the class"
                ],
                &rows
            )
        );
        println!(
            "\n{right} of {} right, {person} to a person, {wrong} wrong; the model alone {alone_right}\n",
            list.len()
        );
    };
    run("Used while writing the questions", &EXAMPLES);
    run("Written afterwards", &UNSEEN);
}
