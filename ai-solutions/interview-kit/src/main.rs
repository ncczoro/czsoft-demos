use czai::cli::{self, Args};
use interview_kit::{build, combine, jobs, refused_requirements};

fn main() {
    let args = Args::parse();
    if args.flag("--scores") {
        let (averages, discuss) = combine(&[
            ("Lan", vec![4, 2, 5, 3]),
            ("Minh", vec![4, 4, 3, 3]),
            ("Hoa", vec![3, 3, 4, 2]),
        ]);
        for (r, a) in averages {
            println!("{r}: {a:.1}");
        }
        println!("Discuss before deciding: {}", discuss.join("; "));
        return;
    }
    let llm = cli::model_or_exit();
    let (mut usable, mut total, mut blocked) = (0, 0, 0);
    for job in jobs() {
        println!("== {} ==\nManager's notes: {}\n", job.title, job.notes);
        for (r, problems) in refused_requirements(&job) {
            println!(
                "Refused before writing questions: \"{r}\" ({})",
                problems.join("; ")
            );
        }
        match build(llm.as_ref(), &job) {
            Ok((items, first_problems)) => {
                for item in &items {
                    println!("{}", item.requirement);
                    for q in &item.questions {
                        println!("  - {q}");
                    }
                    println!(
                        "  1: {}\n  3: {}\n  5: {}",
                        item.guide[0], item.guide[1], item.guide[2]
                    );
                    if !item.problems.is_empty() {
                        println!(
                            "  → a person rewrites this part: {}",
                            item.problems.join("; ")
                        );
                    }
                    total += 1;
                    usable += usize::from(item.problems.is_empty());
                }
                blocked += first_problems;
                println!("\nRequirements with problems on the first draft: {first_problems}\n");
            }
            Err(e) => println!("model error: {e}\n"),
        }
    }
    println!("Usable after checks: {usable} of {total} requirements; {blocked} sent back once.");
}
