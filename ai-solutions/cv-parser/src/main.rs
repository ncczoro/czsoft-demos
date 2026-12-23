use cv_parser::{contacts, months_with, read, redact, samples, shortlist, split};
use czai::cli::{self, Args};
use czai::text;

fn main() {
    let _args = Args::parse();
    let llm = cli::model_or_exit();
    let (
        mut roles_right,
        mut roles_total,
        mut companies_right,
        mut unverified,
        mut degrees_right,
        mut shortlist_right,
    ) = (0, 0, 0, 0, 0, 0);
    let samples = samples();
    for s in &samples {
        let (cv, removed) = redact(s.cv);
        let name = cv.lines().next().unwrap_or_default().trim();
        let (email, phone) = contacts(&cv);
        let (jobs, education) = split(&cv);
        println!("== {name} ==");
        println!(
            "   removed before reading: {}",
            if removed.is_empty() {
                "nothing".into()
            } else {
                removed.join(", ")
            }
        );
        println!(
            "   {} | {}",
            email.unwrap_or("-".into()),
            phone.unwrap_or("-".into())
        );
        match read(llm.as_ref(), &jobs, &education) {
            Ok(r) => {
                for (i, j) in jobs.iter().enumerate() {
                    let months = j.span.1 - j.span.0 + 1;
                    let company = r.companies[i]
                        .clone()
                        .unwrap_or("? (not found in the CV)".into());
                    let title = r.titles[i]
                        .clone()
                        .unwrap_or("? (not found in the CV)".into());
                    println!(
                        "   {} | {} | {} | {} months | {}",
                        r.roles[i],
                        title,
                        company,
                        months,
                        j.skills.join(", ")
                    );
                    roles_total += 1;
                    roles_right += usize::from(r.roles[i] == s.roles[i]);
                    companies_right += usize::from(
                        r.companies[i]
                            .as_deref()
                            .is_some_and(|c| text::fold(c) == text::fold(s.companies[i])),
                    );
                    unverified +=
                        usize::from(r.companies[i].is_none()) + usize::from(r.titles[i].is_none());
                }
                println!(
                    "   {} ({})",
                    r.degree,
                    r.school
                        .clone()
                        .unwrap_or("school ? (not found in the CV)".into())
                );
                degrees_right += usize::from(r.degree == s.degree);
                let (ok, reasons) = shortlist(&jobs, &r.degree);
                shortlist_right += usize::from(ok == s.shortlisted);
                println!(
                    "   Backend Python opening: {} ({})",
                    if ok { "shortlist" } else { "not now" },
                    reasons.join("; ")
                );
                let _ = months_with;
            }
            Err(e) => println!("   model error: {e}"),
        }
        println!();
    }
    println!(
        "Roles right: {roles_right}/{roles_total}; companies right: {companies_right}/{roles_total}; titles or companies not found in the CV: {unverified}; degree level right: {degrees_right}/{}; shortlist decision right: {shortlist_right}/{}",
        samples.len(),
        samples.len()
    );
}
