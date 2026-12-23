use czai::cli;
use czai::text::format_vnd;
use reorder_points::{PRODUCTS, average_year, rule_of_thumb, statistical};

fn main() {
    println!(
        "Each policy simulated for 365 days, 20 times per product (generated demand and lead times).\n"
    );
    let mut rows = Vec::new();
    let (mut stock_a, mut stock_b, mut unmet_a, mut unmet_b, mut demand) =
        (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in PRODUCTS {
        let a_policy = rule_of_thumb(p);
        let b_policy = statistical(p, 0.95);
        let a = average_year(p, a_policy, 20);
        let b = average_year(p, b_policy, 20);
        stock_a += a.average_stock_value;
        stock_b += b.average_stock_value;
        unmet_a += a.unmet;
        unmet_b += b.unmet;
        demand += a.demanded;
        rows.push(vec![
            p.name.to_string(),
            format!(
                "{:.0}±{:.0}/day, {:.0}±{:.1} days",
                p.demand.0, p.demand.1, p.lead_time.0, p.lead_time.1
            ),
            format!(
                "{:.0} / {:.0}",
                b_policy.reorder_point, b_policy.order_quantity
            ),
            format!(
                "{} → {}",
                cli::percent(a.fill_rate()),
                cli::percent(b.fill_rate())
            ),
            format!("{} → {}", a.stockout_days, b.stockout_days),
            format!(
                "{} → {}",
                format_vnd(a.average_stock_value.round() as i64),
                format_vnd(b.average_stock_value.round() as i64)
            ),
        ]);
    }
    println!(
        "{}",
        cli::table(
            &[
                "Product",
                "Demand, lead time",
                "Reorder at / order",
                "Fill rate",
                "Stockout days",
                "Average stock value"
            ],
            &rows
        )
    );
    println!(
        "\nColumns with → show rule of thumb (reorder at 7 days, order 30) → statistical policy (95% service, EOQ)."
    );
    println!(
        "All products: fill rate {} → {}, average stock {} → {}.",
        cli::percent(1.0 - unmet_a / demand),
        cli::percent(1.0 - unmet_b / demand),
        format_vnd(stock_a.round() as i64),
        format_vnd(stock_b.round() as i64)
    );
}
