use czai::cli::{self, Args};
use message_triage::{Router, TEAMS, generate, handwritten};

fn label(team: &str) -> &str {
    TEAMS
        .iter()
        .find(|(t, _)| *t == team)
        .map_or(team, |(_, l)| l)
}

fn main() {
    let args = Args::parse();
    let router = Router::train(&generate(1500, 1));
    let words = args.positional();
    if !words.is_empty() {
        let r = router.route(&words.join(" "));
        match &r.team {
            Some(t) => println!("→ {} ({:.0}% sure)", label(t), r.confidence * 100.0),
            None => println!(
                "→ a person routes it (best guess {}, {:.0}%)",
                label(&r.best_guess),
                r.confidence * 100.0
            ),
        }
        for why in &r.urgent {
            println!("URGENT: {why}");
        }
        return;
    }

    let test = generate(500, 2);
    let right = test
        .iter()
        .filter(|(t, team)| router.route(t).best_guess == *team)
        .count();
    println!("Generated test messages (different seed): {right}/500 routed to the right team.\n");

    let mut rows = Vec::new();
    let (mut auto_right, mut auto, mut flags_right) = (0, 0, 0);
    let hand = handwritten();
    for m in &hand {
        let r = router.route(&m.text);
        let to = match &r.team {
            Some(t) => {
                auto += 1;
                auto_right += usize::from(*t == m.team);
                label(t).to_string()
            }
            None => format!("person ({}?)", label(&r.best_guess)),
        };
        flags_right += usize::from(r.urgent.is_empty() != m.urgent);
        let mark = if r.team.as_deref() == Some(m.team.as_str()) {
            "✓"
        } else if r.team.is_none() {
            "?"
        } else {
            "✗"
        };
        rows.push(vec![
            m.text.chars().take(58).collect(),
            to,
            format!("{:.0}%", r.confidence * 100.0),
            mark.into(),
            r.urgent.join("; "),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Hand-written message",
                "Routed to",
                "Sure",
                "",
                "Urgent because"
            ],
            &rows
        )
    );
    println!(
        "\nHand-written: {auto} of {} routed automatically, {auto_right} of those right; {} to a person.",
        hand.len(),
        hand.len() - auto
    );
    println!("Urgent flags right on {flags_right} of {}.", hand.len());
    if args.flag("--verbose") {
        for (team, l) in TEAMS {
            println!("{l}: {}", router.top_words(team, 8).join(", "));
        }
    }
}
