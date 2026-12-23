use czai::cli::{self, Args};
use listing_writer::{products, write};

fn main() {
    let args = Args::parse();
    let llm = cli::model_or_exit();
    let all = products();
    let chosen: Vec<_> = if args.flag("--eval") {
        all.iter().collect()
    } else {
        all.iter().take(1).collect()
    };
    let mut clean = 0;
    for p in &chosen {
        let (listing, problems) = write(llm.as_ref(), p).unwrap_or_else(|e| cli::fail(e));
        println!(
            "{} ({} characters)",
            listing.title,
            listing.title.chars().count()
        );
        for b in &listing.bullets {
            println!("  • {b}");
        }
        println!("  {}", listing.description);
        if problems.is_empty() {
            clean += 1;
            println!("→ ready for review");
        } else {
            for pr in &problems {
                println!("→ fix: {pr}");
            }
        }
        println!();
    }
    if args.flag("--eval") {
        println!(
            "{clean}/{} listings passed every check, with {}",
            chosen.len(),
            llm.label()
        );
    }
}
