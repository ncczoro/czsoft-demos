use czai::cli::{self, Args};
use meter_reading::{Outcome, read_meter, samples};

fn main() {
    let args = Args::parse();
    let samples = samples();
    if let Some(dir) = args.value("--save") {
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{dir}: {e}"));
        for (i, s) in samples.iter().enumerate() {
            let path = format!("{dir}/meter-{:02}.png", i + 1);
            std::fs::write(&path, s.png(i as u64 + 1)).unwrap_or_else(|e| panic!("{path}: {e}"));
        }
        println!("Saved {} photos in {dir}", samples.len());
        return;
    }
    let llm = cli::model_or_exit();
    let mut rows = Vec::new();
    let (mut read_right, mut accepted_right, mut accepted_wrong, mut asked) = (0, 0, 0, 0);
    for (i, s) in samples.iter().enumerate() {
        let outcome = read_meter(llm.as_ref(), &s.png(i as u64 + 1), &s.meter);
        let shown = s.shown();
        let (said, decision) = match &outcome {
            Outcome::Accepted { reading, used } => {
                if *reading == s.truth {
                    accepted_right += 1;
                } else {
                    accepted_wrong += 1;
                }
                (format!("{reading:06}"), format!("accepted, {used} kWh"))
            }
            Outcome::Check {
                reason,
                whole,
                by_digit,
            } => {
                asked += 1;
                let said = match (whole, by_digit) {
                    (Some(w), Some(d)) if w == d => w.clone(),
                    (Some(w), Some(d)) => format!("{w} / {d}"),
                    _ => "-".into(),
                };
                (said, format!("to a person: {reason}"))
            }
        };
        read_right += usize::from(said == shown);
        rows.push(vec![
            format!("{}. {}", i + 1, s.name),
            shown,
            said,
            decision,
        ]);
    }
    println!(
        "{}",
        cli::table(&["Photo", "Display shows", "Model read", "Decision"], &rows)
    );
    println!();
    println!(
        "Read exactly as shown, both ways: {read_right}/{}",
        samples.len()
    );
    println!("Accepted: {accepted_right} right, {accepted_wrong} wrong; sent to a person: {asked}");
}
