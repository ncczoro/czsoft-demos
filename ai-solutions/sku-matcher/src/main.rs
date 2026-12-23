use czai::cli::{self, Args};
use sku_matcher::{CATALOGUE, Decision, Matcher, supplier_lines};

fn main() {
    let args = Args::parse();
    let m = Matcher::new(CATALOGUE);
    let words = args.positional();
    if !words.is_empty() {
        let line = words.join(" ");
        match m.decide(&line) {
            Decision::Match(i) => println!("→ {}", m.name(i)),
            Decision::Ask(c) => {
                println!("→ a person decides between:");
                for (i, s) in c {
                    println!("   {} ({s:.2})", m.name(i));
                }
            }
            Decision::NotInCatalogue => println!("→ not in the catalogue"),
        }
        return;
    }
    let seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2026);
    let lines = supplier_lines(1000, seed);
    // [matched right, matched wrong, asked, said not in catalogue]
    let mut stocked = [0; 4];
    let mut not_stocked = [0; 4];
    let mut asked_with_right_first = 0;
    let mut examples = Vec::new();
    for (line, truth) in &lines {
        let d = m.decide(line);
        let row = if truth.is_some() {
            &mut stocked
        } else {
            &mut not_stocked
        };
        match &d {
            Decision::Match(i) if Some(*i) == *truth => row[0] += 1,
            Decision::Match(_) => row[1] += 1,
            Decision::Ask(c) => {
                row[2] += 1;
                asked_with_right_first += usize::from(truth.is_some() && Some(c[0].0) == *truth);
            }
            Decision::NotInCatalogue => row[3] += 1,
        }
        if let Decision::Match(i) = d
            && examples.len() < 10
            && text_differs(line, CATALOGUE[i])
        {
            examples.push(vec![line.clone(), CATALOGUE[i].to_string()]);
        }
    }
    println!(
        "{}\n",
        cli::table(&["Supplier wrote", "Matched to"], &examples)
    );
    let total: usize = stocked.iter().sum();
    println!("1,000 generated supplier lines, seed {seed}:");
    println!(
        "  {total} for products we stock: {} matched automatically ({} wrong), {} sent to a person ({} with the right product first), {} called not stocked",
        stocked[0] + stocked[1],
        stocked[1],
        stocked[2],
        asked_with_right_first,
        stocked[3]
    );
    println!(
        "  {} for products we do not stock: {} called not stocked, {} sent to a person, {} matched to something (wrong)",
        not_stocked.iter().sum::<usize>(),
        not_stocked[3],
        not_stocked[2],
        not_stocked[0] + not_stocked[1]
    );
}

fn text_differs(a: &str, b: &str) -> bool {
    czai::text::fold(a) != czai::text::fold(b)
}
