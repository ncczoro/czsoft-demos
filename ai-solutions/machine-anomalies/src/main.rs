use czai::cli;
use machine_anomalies::{Kind, SENSORS, detect, fixed_limit_delay, generate, score};

fn when(minute: usize) -> String {
    format!(
        "day {} {:02}:{:02}",
        minute / 1440 + 1,
        (minute % 1440) / 60,
        minute % 60
    )
}

fn main() {
    let (data, events) = generate(2026);
    let alarms = detect(&data);
    println!(
        "One week of readings per minute from three sensors (generated), {} injected events.\n",
        events.len()
    );
    let rows: Vec<Vec<String>> = alarms
        .iter()
        .map(|a| {
            vec![
                when(a.minute),
                SENSORS[a.sensor].to_string(),
                format!("{:?}", a.kind),
                a.detail.clone(),
            ]
        })
        .collect();
    println!("{}", cli::table(&["When", "Sensor", "Kind", "Why"], &rows));
    let s = score(&alarms, &events);
    println!(
        "\nFound {}/{} injected events; {} alarms outside any event.",
        s.found, s.events, s.false_alarms
    );
    if let (Some(cusum), Some(limit)) = (s.drift_delay_minutes, fixed_limit_delay(&data, &events)) {
        let drift = events
            .iter()
            .find(|e| e.kind == Kind::Drift)
            .expect("drift");
        println!(
            "Bearing wear started {}: CUSUM alarmed after {} h {} min; the fixed 4.5 mm/s limit after {} h {} min.",
            when(drift.start),
            cusum / 60,
            cusum % 60,
            limit / 60,
            limit % 60
        );
    }
}
