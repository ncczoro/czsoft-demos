use czai::cli;
use product_recommender::{Baskets, PRODUCTS, generate, hit_rate};

fn main() {
    let orders = generate(2000, 8, 2026);
    let baskets = Baskets::new(&orders);
    println!("{} generated orders from 2,000 customers.\n", orders.len());
    for item in [0, 8, 15, 6] {
        let rows: Vec<Vec<String>> = baskets
            .together(item, 20, 3)
            .into_iter()
            .map(|p| {
                vec![
                    PRODUCTS[p.other].to_string(),
                    p.together.to_string(),
                    format!("{:.1}×", p.lift),
                    cli::percent(p.confidence),
                ]
            })
            .collect();
        println!(
            "Bought with {}:\n{}\n",
            PRODUCTS[item],
            cli::table(
                &[
                    "Product",
                    "Orders together",
                    "Lift",
                    "Of buyers also bought"
                ],
                &rows
            )
        );
    }
    for k in [3, 5] {
        let (sim, cases) = hit_rate(&orders, k, true);
        let (pop, _) = hit_rate(&orders, k, false);
        println!(
            "Top {k} suggestions containing a product the customer then bought for the first time ({cases} customers): similar products {}, best-sellers {}",
            cli::percent(sim),
            cli::percent(pop)
        );
    }
}
