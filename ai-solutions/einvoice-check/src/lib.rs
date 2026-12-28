//! Electronic invoices (UBL) checked against the arithmetic and identity rules of EN 16931, the
//! European standard behind Peppol, XRechnung and most national formats.
//!
//! Each problem is reported with the rule's official number, the figures that do not agree and what
//! to change, so the person who fixes the invoice does not need to read the standard. Amounts are
//! whole cents throughout; no floating point is involved.

pub mod xml;

use czai::ml::Rng;
use czai::text::cents;
use xml::{Node, escape};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Party {
    pub name: String,
    pub country: String,
    pub vat_id: String,
    pub registration: String,
    /// Any other identifier, such as a GLN or a customer number.
    pub identifier: String,
    /// A tax number under another scheme than VAT.
    pub tax_id: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub name: String,
    /// Millionths of a unit, and of a currency unit for the price: unit prices such as 0.0088 are common.
    pub quantity: i64,
    pub price: i64,
    /// The quantity the price is for, in millionths: 100 when a price is "per 100".
    pub per: i64,
    /// Charges less discounts on this line, in cents.
    pub adjustment: i64,
    pub net: i64,
    pub category: String,
    /// Hundredths of a percent: 1900 is 19%.
    pub rate: i64,
}

/// An allowance (discount) or a charge on the whole invoice.
#[derive(Clone, Debug, PartialEq)]
pub struct Adjustment {
    pub is_charge: bool,
    pub amount: i64,
    pub category: String,
    pub rate: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TaxGroup {
    pub category: String,
    pub rate: i64,
    pub taxable: i64,
    pub tax: i64,
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Invoice {
    pub number: String,
    pub issued: String,
    pub currency: String,
    pub seller: Party,
    pub buyer: Party,
    /// VAT number of the seller's tax representative, if there is one.
    pub representative: String,
    pub delivered: String,
    pub deliver_to: String,
    pub lines: Vec<Line>,
    pub adjustments: Vec<Adjustment>,
    pub groups: Vec<TaxGroup>,
    pub tax_total: i64,
    /// How many VAT totals are in the invoice currency: one.
    pub tax_totals: usize,
    pub sum_of_lines: i64,
    pub without_vat: i64,
    pub with_vat: i64,
    pub allowances: i64,
    pub charges: i64,
    pub prepaid: i64,
    pub rounding: i64,
    pub due: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Severity {
    /// The rule is broken: the receiving system will refuse the invoice.
    Error,
    /// Allowed by the official check's tolerance, but the figures do not agree to the cent.
    Warning,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
    pub fix: String,
}

/// "1234.5" as an integer with `decimals` digits kept. More digits than that are an error.
fn fixed(s: &str, decimals: usize) -> Result<i64, String> {
    let bad = || format!("\"{s}\" is not a plain decimal number with up to {decimals} decimals");
    let (sign, digits) = match s.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, s),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
    let fraction = fraction.trim_end_matches('0');
    if (whole.is_empty() && !digits.starts_with('.'))
        || digits.len() < 2 && whole.is_empty()
        || whole.len() > 13
        || fraction.len() > decimals
        || !whole
            .chars()
            .chain(fraction.chars())
            .all(|c| c.is_ascii_digit())
    {
        return Err(bad());
    }
    format!("{whole}{fraction:0<decimals$}")
        .parse::<i64>()
        .map(|n| sign * n)
        .map_err(|_| bad())
}

/// Rounds a / b to the nearest whole number, halves away from zero.
fn divide(a: i128, b: i128) -> i64 {
    let half = if (a < 0) == (b < 0) { b / 2 } else { -b / 2 };
    ((a + half) / b) as i64
}

const MILLION: i64 = 1_000_000;

fn is_vat(node: &Node) -> bool {
    node.at("TaxScheme/ID")
        .is_some_and(|id| id.eq_ignore_ascii_case("VAT"))
}

fn vat_id(party: &Node) -> String {
    let scheme = party.all("PartyTaxScheme").find(|t| is_vat(t));
    scheme.and_then(|t| t.at("CompanyID")).unwrap_or_default()
}

fn party(node: Option<&Node>) -> Party {
    let Some(p) = node.and_then(|n| n.child("Party")) else {
        return Party::default();
    };
    Party {
        name: p
            .at("PartyLegalEntity/RegistrationName")
            .unwrap_or_default(),
        country: p
            .at("PostalAddress/Country/IdentificationCode")
            .unwrap_or_default(),
        vat_id: vat_id(p),
        registration: p.at("PartyLegalEntity/CompanyID").unwrap_or_default(),
        identifier: p.at("PartyIdentification/ID").unwrap_or_default(),
        tax_id: p
            .all("PartyTaxScheme")
            .filter(|t| !is_vat(t))
            .find_map(|t| t.at("CompanyID"))
            .unwrap_or_default(),
    }
}

/// Reads a UBL invoice or credit note. An amount that is missing counts as zero; one that is not a
/// number is an error.
pub fn read(source: &str) -> Result<Invoice, String> {
    from_node(&xml::parse(source)?)
}

pub fn from_node(doc: &Node) -> Result<Invoice, String> {
    let (line, quantity) = match doc.name.as_str() {
        "Invoice" => ("InvoiceLine", "InvoicedQuantity"),
        "CreditNote" => ("CreditNoteLine", "CreditedQuantity"),
        other => {
            return Err(format!(
                "expected a UBL Invoice or CreditNote, found <{other}>"
            ));
        }
    };
    let empty = Node::default();
    let number = |node: &Node, path: &str, decimals: usize, missing: i64| match node.at(path) {
        Some(text) => fixed(&text, decimals).map_err(|e| format!("{path}: {e}")),
        None => Ok(missing),
    };
    let amount = |node: &Node, path: &str| number(node, path, 2, 0);
    // The VAT category of a line, a discount or a VAT group, when it is one for VAT.
    let category = |node: &Node, name: &str| -> Result<(String, i64), String> {
        match node.child(name).filter(|c| is_vat(c)) {
            Some(c) => Ok((c.at("ID").unwrap_or_default(), amount(c, "Percent")?)),
            None => Ok(Default::default()),
        }
    };
    let adjustment = |a: &Node| -> Result<Adjustment, String> {
        let taxed = a.child("TaxCategory").unwrap_or(&empty);
        Ok(Adjustment {
            is_charge: a.at("ChargeIndicator").as_deref() == Some("true"),
            amount: amount(a, "Amount")?,
            category: taxed.at("ID").unwrap_or_default(),
            rate: amount(taxed, "Percent")?,
        })
    };
    let currency = doc.at("DocumentCurrencyCode").unwrap_or_default();
    let in_currency = |t: &&Node| {
        t.child("TaxAmount")
            .is_some_and(|a| a.attributes.iter().any(|(_, value)| *value == currency))
    };
    let totals = doc.child("LegalMonetaryTotal").unwrap_or(&empty);
    // A second VAT total, in the seller's own currency, may be present.
    let tax = doc.all("TaxTotal").find(in_currency);
    let tax = tax.or(doc.child("TaxTotal")).unwrap_or(&empty);
    Ok(Invoice {
        number: doc.at("ID").unwrap_or_default(),
        issued: doc.at("IssueDate").unwrap_or_default(),
        seller: party(doc.child("AccountingSupplierParty")),
        buyer: party(doc.child("AccountingCustomerParty")),
        representative: doc
            .child("TaxRepresentativeParty")
            .map(vat_id)
            .unwrap_or_default(),
        delivered: doc
            .at("Delivery/ActualDeliveryDate")
            .or(doc.at("InvoicePeriod/StartDate"))
            .or(doc.at("InvoicePeriod/EndDate"))
            .unwrap_or_default(),
        deliver_to: doc
            .at("Delivery/DeliveryLocation/Address/Country/IdentificationCode")
            .unwrap_or_default(),
        lines: doc
            .all(line)
            .map(|l| {
                let item = l.child("Item").unwrap_or(&empty);
                let (category, rate) = category(item, "ClassifiedTaxCategory")?;
                let on_line = l.all("AllowanceCharge").map(adjustment);
                Ok(Line {
                    name: item.at("Name").unwrap_or_default(),
                    quantity: number(l, quantity, 6, MILLION)?,
                    price: number(l, "Price/PriceAmount", 6, 0)?,
                    per: number(l, "Price/BaseQuantity", 6, MILLION)?,
                    adjustment: on_line
                        .map(|a| Ok(signed(&a?)))
                        .sum::<Result<i64, String>>()?,
                    net: amount(l, "LineExtensionAmount")?,
                    category,
                    rate,
                })
            })
            .collect::<Result<_, String>>()?,
        adjustments: doc
            .all("AllowanceCharge")
            .map(adjustment)
            .collect::<Result<_, String>>()?,
        groups: tax
            .all("TaxSubtotal")
            .map(|g| {
                let (category, rate) = category(g, "TaxCategory")?;
                Ok(TaxGroup {
                    category,
                    rate,
                    taxable: amount(g, "TaxableAmount")?,
                    tax: amount(g, "TaxAmount")?,
                    reason: g
                        .at("TaxCategory/TaxExemptionReason")
                        .or(g.at("TaxCategory/TaxExemptionReasonCode"))
                        .unwrap_or_default(),
                })
            })
            .collect::<Result<_, String>>()?,
        currency: currency.clone(),
        tax_total: amount(tax, "TaxAmount")?,
        tax_totals: doc.all("TaxTotal").filter(in_currency).count(),
        sum_of_lines: amount(totals, "LineExtensionAmount")?,
        without_vat: amount(totals, "TaxExclusiveAmount")?,
        with_vat: amount(totals, "TaxInclusiveAmount")?,
        allowances: amount(totals, "AllowanceTotalAmount")?,
        charges: amount(totals, "ChargeTotalAmount")?,
        prepaid: amount(totals, "PrepaidAmount")?,
        rounding: amount(totals, "PayableRoundingAmount")?,
        due: amount(totals, "PayableAmount")?,
    })
}

fn signed(a: &Adjustment) -> i64 {
    if a.is_charge { a.amount } else { -a.amount }
}

/// ISO 3166-1 country codes, plus EL (Greece) and XI (Northern Ireland), which VAT numbers use.
const COUNTRY_CODES: &str = "AD AE AF AG AI AL AM AO AQ AR AS AT AU AW AX AZ BA BB BD BE BF BG BH BI BJ BL BM BN BO BQ BR BS BT BV BW BY BZ CA CC CD CF CG CH CI CK CL CM CN CO CR CU CV CW CX CY CZ DE DJ DK DM DO DZ EC EE EG EH EL ER ES ET FI FJ FK FM FO FR GA GB GD GE GF GG GH GI GL GM GN GP GQ GR GS GT GU GW GY HK HM HN HR HT HU ID IE IL IM IN IO IQ IR IS IT JE JM JO JP KE KG KH KI KM KN KP KR KW KY KZ LA LB LC LI LK LR LS LT LU LV LY MA MC MD ME MF MG MH MK ML MM MN MO MP MQ MR MS MT MU MV MW MX MY MZ NA NC NE NF NG NI NL NO NP NR NU NZ OM PA PE PF PG PH PK PL PM PN PR PS PT PW PY QA RE RO RS RU RW SA SB SC SD SE SG SH SI SJ SK SL SM SN SO SR SS ST SV SX SY SZ TC TD TF TG TH TJ TK TL TM TN TO TR TT TV TW TZ UA UG UM US UY UZ VA VC VE VG VI VN VU WF WS XI YE YT ZA ZM ZW";

/// The rules for a VAT category: taxable amount, VAT amount, reason for no VAT, rate on the line.
fn rules_for(category: &str) -> [&'static str; 4] {
    match category {
        "S" => ["BR-S-08", "BR-S-09", "", "BR-S-05"],
        "AE" => ["BR-AE-08", "BR-AE-09", "BR-AE-10", "BR-AE-05"],
        "K" => ["BR-IC-08", "BR-IC-09", "BR-IC-10", "BR-IC-05"],
        "E" => ["BR-E-08", "BR-E-09", "BR-E-10", "BR-E-05"],
        "G" => ["BR-G-08", "BR-G-09", "BR-G-10", "BR-G-05"],
        "O" => ["BR-O-08", "BR-O-09", "BR-O-10", "BR-O-05"],
        "Z" => ["BR-Z-08", "BR-Z-09", "", "BR-Z-05"],
        _ => ["", "BR-CO-17", "", ""],
    }
}

fn percent(rate: i64) -> String {
    let text = format!("{}.{:02}", rate / 100, rate % 100);
    format!("{}%", text.trim_end_matches('0').trim_end_matches('.'))
}

/// Whether this demo covers a rule of the standard.
pub fn reports(rule: &str) -> bool {
    const OTHERS: [&str; 23] = [
        "BR-02", "BR-03", "BR-05", "BR-06", "BR-07", "BR-09", "BR-11", "BR-16", "BR-CO-04",
        "BR-CO-09", "BR-CO-10", "BR-CO-11", "BR-CO-12", "BR-CO-13", "BR-CO-14", "BR-CO-15",
        "BR-CO-16", "BR-CO-18", "BR-CO-26", "BR-S-02", "BR-AE-02", "BR-IC-02", "BR-IC-11",
    ];
    let of_categories = ["S", "AE", "K", "E", "G", "O", "Z", ""].map(rules_for);
    rule == "BR-IC-12" || OTHERS.contains(&rule) || of_categories.as_flattened().contains(&rule)
}

/// Every rule that does not hold, in the order a person would fix them.
pub fn check(inv: &Invoice) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    let mut add = |rule, severity, message: String, fix: String| {
        out.push(Finding {
            rule,
            severity,
            message,
            fix,
        });
    };
    use Severity::{Error, Warning};

    // Who and when.
    for (rule, value, what) in [
        ("BR-02", &inv.number, "an invoice number"),
        ("BR-03", &inv.issued, "an issue date"),
        ("BR-05", &inv.currency, "a currency code"),
        ("BR-06", &inv.seller.name, "the seller's name"),
        ("BR-07", &inv.buyer.name, "the buyer's name"),
        ("BR-09", &inv.seller.country, "the seller's country code"),
        ("BR-11", &inv.buyer.country, "the buyer's country code"),
    ] {
        if value.is_empty() {
            add(
                rule,
                Error,
                format!(
                    "The invoice has no {}.",
                    what.trim_start_matches("an ")
                        .trim_start_matches("a ")
                        .trim_start_matches("the ")
                ),
                format!("Add {what}."),
            );
        }
    }
    let seller = &inv.seller;
    if [&seller.vat_id, &seller.registration, &seller.identifier]
        .iter()
        .all(|id| id.is_empty())
    {
        add(
            "BR-CO-26",
            Error,
            "The seller has no VAT number, company registration number or other identifier.".into(),
            "Add one of them so the buyer's system can recognise the supplier.".into(),
        );
    }
    for (who, vat_id, country) in [
        ("seller", &inv.seller.vat_id, &inv.seller.country),
        ("buyer", &inv.buyer.vat_id, &inv.buyer.country),
        (
            "tax representative",
            &inv.representative,
            &inv.buyer.country,
        ),
    ] {
        let prefix: String = vat_id.chars().take(2).collect();
        let ok = prefix.len() == 2 && COUNTRY_CODES.split(' ').any(|c| c == prefix);
        if !vat_id.is_empty() && !ok {
            add(
                "BR-CO-09",
                Error,
                format!(
                    "The {who}'s VAT number \"{}\" has no country prefix.",
                    vat_id
                ),
                format!(
                    "Write it with the country code first, for example {}{}.",
                    if country.is_empty() { "DE" } else { country },
                    vat_id
                ),
            );
        }
    }

    // Lines.
    if inv.lines.is_empty() {
        add(
            "BR-16",
            Error,
            "The invoice has no lines.".into(),
            "Add at least one line.".into(),
        );
    }
    for (i, l) in inv.lines.iter().enumerate() {
        let n = i + 1;
        if l.category.is_empty() {
            add(
                "BR-CO-04",
                Error,
                format!("Line {n} ({}) has no VAT category.", l.name),
                "Set the category: S standard, Z zero, E exempt, AE reverse charge, K intra-EU supply.".into(),
            );
        }
        if l.per <= 0 {
            add(
                "PEPPOL-EN16931-R121",
                Error,
                format!(
                    "Line {n} ({}): the price is for a quantity of zero or less.",
                    l.name
                ),
                "Give the quantity the price is for, or leave it out for a price per unit.".into(),
            );
        } else {
            // cents = millionths × millionths / millionths / 10,000
            let priced = i128::from(l.quantity) * i128::from(l.price);
            let expected = divide(priced, i128::from(l.per) * 10_000) + l.adjustment;
            // The official check accepts a difference of up to 0.02.
            let off = (expected - l.net).abs();
            if off > 0 {
                add(
                    "PEPPOL-EN16931-R120",
                    if off > 2 { Error } else { Warning },
                    format!(
                        "Line {n} ({}): quantity × price, with the line's own discounts and charges, is {}; the line says {}.",
                        l.name,
                        cents(expected),
                        cents(l.net)
                    ),
                    "Correct the quantity, the price or the line amount.".into(),
                );
            }
        }
        let rule = rules_for(&l.category)[3];
        if l.category == "S" && l.rate <= 0 {
            add(
                rule,
                Error,
                format!(
                    "Line {n} ({}) is standard rated at {}.",
                    l.name,
                    percent(l.rate)
                ),
                "Give the rate, or use category Z, E, AE or K.".into(),
            );
        } else if l.category != "S" && !rule.is_empty() && l.rate != 0 {
            add(
                rule,
                Error,
                format!(
                    "Line {n} ({}) charges {} on a supply without VAT.",
                    l.name,
                    percent(l.rate)
                ),
                "Set the rate to 0.".into(),
            );
        }
    }

    // VAT breakdown: one group per category and rate, each tied to its lines.
    if inv.groups.is_empty() {
        add(
            "BR-CO-18",
            Error,
            "There is no VAT breakdown.".into(),
            "Add one group per VAT category and rate.".into(),
        );
    }
    let base = |category: &str, rate: i64| -> i64 {
        inv.lines
            .iter()
            .filter(|l| l.category == category && l.rate == rate)
            .map(|l| l.net)
            .sum::<i64>()
            + inv
                .adjustments
                .iter()
                .filter(|a| a.category == category && a.rate == rate)
                .map(signed)
                .sum::<i64>()
    };
    for g in &inv.groups {
        let label = format!("{} {}", g.category, percent(g.rate));
        let standard = matches!(g.category.as_str(), "S" | "");
        let [rule_base, rule_tax, rule_reason, _] = rules_for(&g.category);
        let expected = base(&g.category, g.rate);
        let off = (expected - g.taxable).abs();
        if off > 0 && !rule_base.is_empty() {
            // For standard-rated groups the official check accepts differences below one currency unit.
            add(
                rule_base,
                if off < 100 && standard { Warning } else { Error },
                format!(
                    "VAT group {label}: the lines add up to {}, the group says {}.",
                    cents(expected),
                    cents(g.taxable)
                ),
                "Recalculate the taxable amount from the lines, discounts and charges in this group.".into(),
            );
        }
        let tax = divide(i128::from(g.taxable) * i128::from(g.rate), 10_000);
        let off = (tax - g.tax).abs();
        if off > 0 {
            add(
                rule_tax,
                if off < 100 && standard {
                    Warning
                } else {
                    Error
                },
                format!(
                    "VAT group {label}: {} of {} is {}, the group says {}.",
                    percent(g.rate),
                    cents(g.taxable),
                    cents(tax),
                    cents(g.tax)
                ),
                "Calculate VAT on the group's total, not line by line.".into(),
            );
        }
        if !rule_reason.is_empty() && g.reason.is_empty() {
            add(
                rule_reason,
                Error,
                format!("VAT group {label} gives no reason for charging no VAT."),
                format!(
                    "Add the reason, for example \"{}\".",
                    reason_for(&g.category)
                ),
            );
        }
    }
    let uses = |category: &str| inv.lines.iter().any(|l| l.category == category);
    let seller_vat = [&inv.seller.vat_id, &inv.seller.tax_id, &inv.representative]
        .iter()
        .any(|id| !id.is_empty());
    if uses("S") && !seller_vat {
        add(
            "BR-S-02",
            Error,
            "VAT is charged but the seller gives no VAT number.".into(),
            "Add the seller's VAT number.".into(),
        );
    }
    // Under reverse charge a legal registration number will do for the buyer.
    let buyer_vat = !inv.buyer.vat_id.is_empty();
    let buyer_known = buyer_vat || !inv.buyer.registration.is_empty();
    for (category, rule, buyer) in [
        ("AE", "BR-AE-02", buyer_known),
        ("K", "BR-IC-02", buyer_vat),
    ] {
        if uses(category) && !(seller_vat && buyer) {
            add(
                rule,
                Error,
                "No VAT is charged, which needs the VAT numbers of both sides.".into(),
                format!(
                    "Add the {}'s VAT number.",
                    if seller_vat { "buyer" } else { "seller" }
                ),
            );
        }
    }
    let intra = inv.groups.iter().any(|g| g.category == "K");
    if intra && inv.delivered.is_empty() {
        add(
            "BR-IC-11",
            Error,
            "An intra-EU supply needs a delivery date.".into(),
            "Add the actual delivery date or the invoicing period.".into(),
        );
    }
    if intra && inv.deliver_to.is_empty() {
        add(
            "BR-IC-12",
            Error,
            "An intra-EU supply needs the country it was delivered to.".into(),
            "Add the deliver-to country code.".into(),
        );
    }

    if inv.tax_totals > 1 {
        add(
            "BR-CO-15",
            Error,
            format!(
                "The invoice has {} VAT totals in {}.",
                inv.tax_totals, inv.currency
            ),
            "Keep one. A second total is only for VAT in the seller's own currency.".into(),
        );
    }

    // Totals, in the order they build on each other.
    let lines: i64 = inv.lines.iter().map(|l| l.net).sum();
    let sum = |charge: bool| -> i64 {
        inv.adjustments
            .iter()
            .filter(|a| a.is_charge == charge)
            .map(|a| a.amount)
            .sum()
    };
    let tax = match inv.groups.as_slice() {
        [] => inv.tax_total,
        groups => groups.iter().map(|g| g.tax).sum(),
    };
    for (rule, what, says, should, how) in [
        (
            "BR-CO-10",
            "Sum of the lines",
            inv.sum_of_lines,
            lines,
            "the lines add up to",
        ),
        (
            "BR-CO-11",
            "Total of discounts",
            inv.allowances,
            sum(false),
            "the discounts add up to",
        ),
        (
            "BR-CO-12",
            "Total of charges",
            inv.charges,
            sum(true),
            "the charges add up to",
        ),
        (
            "BR-CO-13",
            "Total without VAT",
            inv.without_vat,
            inv.sum_of_lines - inv.allowances + inv.charges,
            "lines − discounts + charges is",
        ),
        (
            "BR-CO-14",
            "Total VAT",
            inv.tax_total,
            tax,
            "the VAT groups add up to",
        ),
        (
            "BR-CO-15",
            "Total with VAT",
            inv.with_vat,
            inv.without_vat + inv.tax_total,
            "total without VAT + VAT is",
        ),
        (
            "BR-CO-16",
            "Amount due",
            inv.due,
            inv.with_vat - inv.prepaid + inv.rounding,
            "total with VAT − paid + rounding is",
        ),
    ] {
        if says != should {
            add(
                rule,
                Error,
                format!(
                    "{what}: the invoice says {}, but {how} {}.",
                    cents(says),
                    cents(should)
                ),
                format!(
                    "Change it to {}, or correct the figures it is built from.",
                    cents(should)
                ),
            );
        }
    }
    out
}

/// Writes the invoice as UBL.
pub fn write(inv: &Invoice) -> String {
    let c = &inv.currency;
    let money = |name: &str, n: i64| {
        format!(
            "<cbc:{name} currencyID=\"{c}\">{}</cbc:{name}>",
            cents(n).replace(',', "")
        )
    };
    let rate = |r: i64| format!("{}.{:02}", r / 100, r % 100);
    let tag = |name: &str, value: &str| {
        if value.is_empty() {
            String::new()
        } else {
            format!("<cbc:{name}>{}</cbc:{name}>", escape(value))
        }
    };
    let scheme = "<cac:TaxScheme><cbc:ID>VAT</cbc:ID></cac:TaxScheme>";
    let party = |p: &Party| {
        let vat = if p.vat_id.is_empty() {
            String::new()
        } else {
            format!(
                "<cac:PartyTaxScheme>{}{scheme}</cac:PartyTaxScheme>",
                tag("CompanyID", &p.vat_id)
            )
        };
        format!(
            "<cac:Party>{}<cac:PostalAddress><cac:Country>{}</cac:Country></cac:PostalAddress>{vat}<cac:PartyLegalEntity>{}{}</cac:PartyLegalEntity></cac:Party>",
            if p.identifier.is_empty() {
                String::new()
            } else {
                format!(
                    "<cac:PartyIdentification>{}</cac:PartyIdentification>",
                    tag("ID", &p.identifier)
                )
            },
            tag("IdentificationCode", &p.country),
            tag("RegistrationName", &p.name),
            tag("CompanyID", &p.registration)
        )
    };
    let mut x = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Invoice xmlns=\"urn:oasis:names:specification:ubl:schema:xsd:Invoice-2\" xmlns:cac=\"urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2\" xmlns:cbc=\"urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2\">\n",
    );
    x += &format!(
        "{}{}<cbc:InvoiceTypeCode>380</cbc:InvoiceTypeCode>{}\n",
        tag("ID", &inv.number),
        tag("IssueDate", &inv.issued),
        tag("DocumentCurrencyCode", c)
    );
    x += &format!(
        "<cac:AccountingSupplierParty>{}</cac:AccountingSupplierParty>\n",
        party(&inv.seller)
    );
    x += &format!(
        "<cac:AccountingCustomerParty>{}</cac:AccountingCustomerParty>\n",
        party(&inv.buyer)
    );
    if !inv.delivered.is_empty() || !inv.deliver_to.is_empty() {
        x += &format!(
            "<cac:Delivery>{}<cac:DeliveryLocation><cac:Address><cac:Country>{}</cac:Country></cac:Address></cac:DeliveryLocation></cac:Delivery>\n",
            tag("ActualDeliveryDate", &inv.delivered),
            tag("IdentificationCode", &inv.deliver_to)
        );
    }
    for a in &inv.adjustments {
        x += &format!(
            "<cac:AllowanceCharge><cbc:ChargeIndicator>{}</cbc:ChargeIndicator>{}<cac:TaxCategory><cbc:ID>{}</cbc:ID><cbc:Percent>{}</cbc:Percent>{scheme}</cac:TaxCategory></cac:AllowanceCharge>\n",
            a.is_charge,
            money("Amount", a.amount),
            a.category,
            rate(a.rate)
        );
    }
    x += &format!("<cac:TaxTotal>{}", money("TaxAmount", inv.tax_total));
    for g in &inv.groups {
        x += &format!(
            "<cac:TaxSubtotal>{}{}<cac:TaxCategory><cbc:ID>{}</cbc:ID><cbc:Percent>{}</cbc:Percent>{}{scheme}</cac:TaxCategory></cac:TaxSubtotal>",
            money("TaxableAmount", g.taxable),
            money("TaxAmount", g.tax),
            g.category,
            rate(g.rate),
            tag("TaxExemptionReason", &g.reason)
        );
    }
    x += "</cac:TaxTotal>\n";
    x += &format!(
        "<cac:LegalMonetaryTotal>{}{}{}{}{}{}{}{}</cac:LegalMonetaryTotal>\n",
        money("LineExtensionAmount", inv.sum_of_lines),
        money("TaxExclusiveAmount", inv.without_vat),
        money("TaxInclusiveAmount", inv.with_vat),
        money("AllowanceTotalAmount", inv.allowances),
        money("ChargeTotalAmount", inv.charges),
        money("PrepaidAmount", inv.prepaid),
        money("PayableRoundingAmount", inv.rounding),
        money("PayableAmount", inv.due)
    );
    for (i, l) in inv.lines.iter().enumerate() {
        let category = if l.category.is_empty() {
            String::new()
        } else {
            format!(
                "<cac:ClassifiedTaxCategory><cbc:ID>{}</cbc:ID><cbc:Percent>{}</cbc:Percent>{scheme}</cac:ClassifiedTaxCategory>",
                l.category,
                rate(l.rate)
            )
        };
        let six = |n: i64| format!("{}.{:06}", n / MILLION, n % MILLION);
        let own = match l.adjustment {
            0 => String::new(),
            n => format!(
                "<cac:AllowanceCharge><cbc:ChargeIndicator>{}</cbc:ChargeIndicator>{}</cac:AllowanceCharge>",
                n > 0,
                money("Amount", n.abs())
            ),
        };
        x += &format!(
            "<cac:InvoiceLine><cbc:ID>{}</cbc:ID><cbc:InvoicedQuantity unitCode=\"C62\">{}</cbc:InvoicedQuantity>{}{own}<cac:Item>{}{category}</cac:Item><cac:Price><cbc:PriceAmount currencyID=\"{c}\">{}</cbc:PriceAmount><cbc:BaseQuantity>{}</cbc:BaseQuantity></cac:Price></cac:InvoiceLine>\n",
            i + 1,
            six(l.quantity),
            money("LineExtensionAmount", l.net),
            tag("Name", &l.name),
            six(l.price),
            six(l.per)
        );
    }
    x + "</Invoice>\n"
}

fn reason_for(category: &str) -> &'static str {
    match category {
        "AE" => "Reverse charge",
        "K" => "Intra-community supply",
        "G" => "Export outside the EU",
        "O" => "Not subject to VAT",
        "E" => "Exempt from VAT",
        _ => "",
    }
}

/// Fills in every calculated figure from the lines, discounts and charges.
pub fn total_up(inv: &mut Invoice) {
    let mut keys: Vec<(String, i64)> = Vec::new();
    for (category, rate) in inv
        .lines
        .iter()
        .map(|l| (l.category.clone(), l.rate))
        .chain(inv.adjustments.iter().map(|a| (a.category.clone(), a.rate)))
    {
        if !keys.contains(&(category.clone(), rate)) {
            keys.push((category, rate));
        }
    }
    inv.groups = keys
        .into_iter()
        .map(|(category, rate)| {
            let taxable = inv
                .lines
                .iter()
                .filter(|l| l.category == category && l.rate == rate)
                .map(|l| l.net)
                .sum::<i64>()
                + inv
                    .adjustments
                    .iter()
                    .filter(|a| a.category == category && a.rate == rate)
                    .map(signed)
                    .sum::<i64>();
            TaxGroup {
                tax: divide(i128::from(taxable) * i128::from(rate), 10_000),
                reason: reason_for(&category).into(),
                category,
                rate,
                taxable,
            }
        })
        .collect();
    inv.sum_of_lines = inv.lines.iter().map(|l| l.net).sum();
    inv.allowances = inv
        .adjustments
        .iter()
        .filter(|a| !a.is_charge)
        .map(|a| a.amount)
        .sum();
    inv.charges = inv
        .adjustments
        .iter()
        .filter(|a| a.is_charge)
        .map(|a| a.amount)
        .sum();
    inv.without_vat = inv.sum_of_lines - inv.allowances + inv.charges;
    inv.tax_total = inv.groups.iter().map(|g| g.tax).sum();
    inv.tax_totals = 1;
    inv.with_vat = inv.without_vat + inv.tax_total;
    inv.due = inv.with_vat - inv.prepaid + inv.rounding;
}

const COUNTRIES: [(&str, i64, i64); 6] = [
    ("DE", 1900, 700),
    ("FR", 2000, 550),
    ("BE", 2100, 600),
    ("NL", 2100, 900),
    ("IT", 2200, 1000),
    ("PL", 2300, 800),
];
const GOODS: [&str; 8] = [
    "Coffee beans 1 kg",
    "Office chair",
    "LED panel 60×60",
    "Consulting hours",
    "Printer paper",
    "Steel bracket",
    "Olive oil 5 l",
    "Safety gloves",
];

/// A correct invoice with random lines: domestic, reverse charge or intra-EU.
pub fn sample(rng: &mut Rng) -> Invoice {
    let (country, standard, reduced) = *rng.pick(&COUNTRIES);
    let kind = rng.range(0, 4);
    let buyer_country = if kind < 2 {
        country
    } else {
        COUNTRIES
            .iter()
            .map(|c| c.0)
            .find(|c| *c != country)
            .expect("another country")
    };
    let number = rng.range(100_000_000, 999_999_999);
    let mut inv = Invoice {
        number: format!("INV-{}", rng.range(1000, 9999)),
        issued: format!("2026-{:02}-{:02}", rng.range(1, 13), rng.range(1, 29)),
        currency: "EUR".into(),
        seller: Party {
            name: "Sample Supplies & Co".into(),
            country: country.into(),
            vat_id: format!("{country}{number}"),
            registration: format!("HRB {}", rng.range(1000, 99_999)),
            ..Party::default()
        },
        buyer: Party {
            name: "Example Retail".into(),
            country: buyer_country.into(),
            vat_id: format!("{buyer_country}{}", rng.range(100_000_000, 999_999_999)),
            ..Party::default()
        },
        ..Invoice::default()
    };
    let (category, rates) = match kind {
        0 | 1 => ("S", vec![standard, reduced]),
        2 => ("AE", vec![0]),
        _ => ("K", vec![0]),
    };
    if category == "K" {
        inv.delivered = inv.issued.clone();
        inv.deliver_to = buyer_country.into();
    }
    for _ in 0..rng.range(1, 9) {
        let quantity = if rng.chance(0.3) {
            rng.range(1, 40) * MILLION / 4
        } else {
            rng.range(1, 60) * MILLION
        };
        // Some goods are priced per hundred, some lines carry their own discount.
        let per = if rng.chance(0.15) {
            100 * MILLION
        } else {
            MILLION
        };
        let price = rng.range(95, 25_000) * 10_000 + if rng.chance(0.2) { 1250 } else { 0 };
        let gross = divide(
            i128::from(quantity) * i128::from(price),
            i128::from(per) * 10_000,
        );
        let adjustment = if rng.chance(0.2) { -(gross / 20) } else { 0 };
        inv.lines.push(Line {
            name: rng.pick(&GOODS).to_string(),
            quantity,
            price,
            per,
            adjustment,
            net: gross + adjustment,
            category: category.into(),
            rate: *rng.pick(&rates),
        });
    }
    let rate = inv.lines[0].rate;
    if rng.chance(0.4) {
        let amount = inv.lines[0].net / 10;
        inv.adjustments.push(Adjustment {
            is_charge: false,
            amount,
            category: category.into(),
            rate,
        });
    }
    if rng.chance(0.3) {
        inv.adjustments.push(Adjustment {
            is_charge: true,
            amount: rng.range(500, 4000),
            category: category.into(),
            rate,
        });
    }
    if rng.chance(0.2) {
        inv.prepaid = 1000;
    }
    total_up(&mut inv);
    inv
}

/// Mistakes seen in real invoices, each with the rule that should catch it.
pub type Fault = (&'static str, &'static str, fn(&mut Invoice));

pub const FAULTS: [Fault; 14] = [
    ("Two digits swapped in the amount due", "BR-CO-16", |i| {
        i.due += 900
    }),
    ("Total with VAT off by one cent", "BR-CO-15", |i| {
        i.with_vat += 1;
        i.due += 1;
    }),
    ("VAT left out of the total", "BR-CO-14", |i| {
        i.tax_total = 0;
        i.with_vat = i.without_vat;
        i.due = i.with_vat - i.prepaid;
    }),
    ("A line removed, totals not updated", "BR-CO-10", |i| {
        i.lines.pop();
    }),
    (
        "Line amount does not match quantity × price",
        "PEPPOL-EN16931-R120",
        |i| {
            i.lines[0].net += 5000;
            total_up(i);
        },
    ),
    ("VAT of a group charged at the wrong rate", "BR-S-09", |i| {
        let g = &mut i.groups[0];
        g.tax = g.taxable / 2;
        i.tax_total = i.groups.iter().map(|g| g.tax).sum();
        i.with_vat = i.without_vat + i.tax_total;
        i.due = i.with_vat - i.prepaid;
    }),
    ("A discount missing from the totals", "BR-CO-11", |i| {
        let l = &i.lines[0];
        i.adjustments.push(Adjustment {
            is_charge: false,
            amount: 700,
            category: l.category.clone(),
            rate: l.rate,
        });
    }),
    (
        "Seller's VAT number without its country prefix",
        "BR-CO-09",
        |i| i.seller.vat_id = i.seller.vat_id[2..].into(),
    ),
    ("Seller has no identifier at all", "BR-CO-26", |i| {
        i.seller.vat_id.clear();
        i.seller.registration.clear();
    }),
    ("Buyer's country missing", "BR-11", |i| {
        i.buyer.country.clear()
    }),
    ("Currency missing", "BR-05", |i| i.currency.clear()),
    ("A line without a VAT category", "BR-CO-04", |i| {
        i.lines[0].category.clear()
    }),
    ("Invoice number missing", "BR-02", |i| i.number.clear()),
    ("Standard-rated line at 0%", "BR-S-05", |i| {
        for l in &mut i.lines {
            l.category = "S".into();
            l.rate = 0;
        }
        total_up(i);
    }),
];

/// A random invoice with one fault. Faults in the VAT figures need an invoice that charges VAT.
pub fn broken(rng: &mut Rng, (_, rule, break_it): &Fault) -> Invoice {
    let mut inv = loop {
        let inv = sample(rng);
        if inv.tax_total > 0 || !matches!(*rule, "BR-CO-14" | "BR-S-09") {
            break inv;
        }
    };
    break_it(&mut inv);
    inv
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(inv: &Invoice) -> Vec<&'static str> {
        check(&read(&write(inv)).unwrap())
            .iter()
            .map(|f| f.rule)
            .collect()
    }

    #[test]
    fn correct_invoices_pass_after_a_round_trip_through_xml() {
        let mut rng = Rng::new(1);
        for _ in 0..200 {
            let inv = sample(&mut rng);
            assert_eq!(read(&write(&inv)).unwrap(), inv);
            assert_eq!(rules(&inv), Vec::<&str>::new());
        }
    }

    #[test]
    fn every_fault_is_found_by_its_rule() {
        let mut rng = Rng::new(2);
        for fault in &FAULTS {
            let (what, rule, _) = fault;
            for _ in 0..20 {
                let inv = broken(&mut rng, fault);
                assert!(rules(&inv).contains(rule), "{what}: {:?}", rules(&inv));
            }
        }
    }

    #[test]
    fn small_vat_differences_are_warnings_as_in_the_official_check() {
        let mut inv = sample(&mut Rng::new(9));
        inv.lines.truncate(1);
        inv.lines[0].category = "S".into();
        inv.lines[0].rate = 1900;
        inv.adjustments.clear();
        total_up(&mut inv);
        inv.groups[0].tax += 2;
        inv.tax_total += 2;
        inv.with_vat += 2;
        inv.due += 2;
        let found = check(&inv);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].rule, &found[0].severity),
            ("BR-S-09", &Severity::Warning)
        );
    }

    #[test]
    fn supplies_without_vat_need_both_numbers_and_a_reason() {
        let mut rng = Rng::new(3);
        let mut inv = loop {
            let inv = sample(&mut rng);
            if inv.lines[0].category == "K" {
                break inv;
            }
        };
        inv.buyer.vat_id.clear();
        inv.delivered.clear();
        inv.deliver_to.clear();
        inv.groups[0].reason.clear();
        assert_eq!(
            rules(&inv),
            vec!["BR-IC-10", "BR-IC-02", "BR-IC-11", "BR-IC-12"]
        );
    }

    #[test]
    fn amounts_are_exact_and_strange_numbers_are_refused() {
        assert_eq!(fixed("1234.5", 2), Ok(123_450));
        assert_eq!(fixed("-0.07", 2), Ok(-7));
        assert_eq!(fixed("10.500", 2), Ok(1050));
        for bad in ["1,234.50", "12.345", "1e5", "", "NaN", "."] {
            assert!(fixed(bad, 2).is_err(), "{bad}");
        }
        assert_eq!(divide(-25, 10), -3);
        assert_eq!(divide(25, 10), 3);
        assert!(read("<Order/>").is_err());
    }
}
