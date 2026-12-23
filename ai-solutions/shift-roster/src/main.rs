use czai::cli;
use shift_roster::{
    DAYS, ROLES, SHIFTS, STAFF, capacity, cost, greedy, hours, improve, slots, violations,
};

fn main() {
    let s = slots();
    let started = std::time::Instant::now();
    let g = greedy(&s);
    let r = improve(&s, g.clone(), 30_000, 1);
    println!(
        "{} slots in the week; {} staff whose contracts cover {} shifts. Roster built in {:.1} s.\n",
        s.len(),
        STAFF.len(),
        capacity(),
        started.elapsed().as_secs_f64()
    );
    let mut rows = Vec::new();
    for (shift, (label, _)) in SHIFTS.iter().enumerate() {
        for (role, role_name) in ROLES.iter().enumerate() {
            let mut row = vec![
                if role == 0 {
                    label.to_string()
                } else {
                    String::new()
                },
                role_name.to_string(),
            ];
            for day in 0..DAYS.len() {
                let names: Vec<&str> = s
                    .iter()
                    .zip(&r)
                    .filter(|(x, _)| x.day == day && x.shift == shift && x.role == role)
                    .map(|(_, w)| w.map_or("—", |p| STAFF[p].name))
                    .collect();
                row.push(names.join(", "));
            }
            rows.push(row);
        }
    }
    let mut headers = vec!["Shift", "Role"];
    headers.extend(DAYS.iter().copied());
    println!("{}", cli::table(&headers, &rows));
    let rows: Vec<Vec<String>> = STAFF
        .iter()
        .enumerate()
        .map(|(p, person)| {
            vec![
                person.name.to_string(),
                format!("{} h", hours(&s, &g, p)),
                format!("{} h", hours(&s, &r, p)),
                format!("{} h", person.contract_hours),
            ]
        })
        .collect();
    println!(
        "\n{}",
        cli::table(
            &["Person", "Greedy", "After local search", "Contract"],
            &rows
        )
    );
    let unfilled = r.iter().filter(|x| x.is_none()).count();
    println!(
        "\nHard-rule violations: {}. Unfilled slots: {unfilled}. Cost {:.0} (greedy) → {:.0}.",
        violations(&s, &r).len(),
        cost(&s, &g),
        cost(&s, &r)
    );
}
