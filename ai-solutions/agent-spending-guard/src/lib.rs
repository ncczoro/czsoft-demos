//! Decides whether a software agent may make a payment.
//!
//! The owner signs a mandate: which agent, which shops, how much for one purchase, how much in all,
//! until when. The agent cannot change it. Every payment is checked against the mandate and what was
//! already spent, and an approved payment gets a permit for exactly that shop and that amount. No
//! model takes part: an agent can be talked into anything, arithmetic cannot.

pub mod sha;

use sha::{hex, hmac_sha256, same};
use std::collections::HashMap;

/// Amounts are in the smallest unit (cents). Times are seconds since 1970.
#[derive(Clone, Debug, PartialEq)]
pub struct Mandate {
    pub id: String,
    pub agent: String,
    /// Domains. `shop.example` covers `www.shop.example`, never `shop.example.other.test`.
    pub shops: Vec<String>,
    pub currency: String,
    pub per_purchase: i64,
    /// Above this the owner is asked first.
    pub ask_above: i64,
    pub total: i64,
    pub purchases: usize,
    pub from: i64,
    pub until: i64,
}

impl Mandate {
    /// Every field with its length in front, so that no two mandates give the same bytes.
    fn bytes(&self) -> Vec<u8> {
        let mut parts = vec![
            self.id.clone(),
            self.agent.clone(),
            self.currency.clone(),
            self.per_purchase.to_string(),
            self.ask_above.to_string(),
            self.total.to_string(),
            self.purchases.to_string(),
            self.from.to_string(),
            self.until.to_string(),
        ];
        parts.extend(self.shops.iter().cloned());
        pack("mandate", &parts)
    }

    pub fn sign(&self, key: &[u8]) -> String {
        hex(&hmac_sha256(key, &self.bytes()))
    }
}

fn pack(kind: &str, parts: &[String]) -> Vec<u8> {
    let mut out = format!("{kind}/1;").into_bytes();
    for p in parts {
        out.extend(format!("{}:", p.len()).into_bytes());
        out.extend(p.as_bytes());
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Payment {
    pub mandate: String,
    pub agent: String,
    pub shop: String,
    pub amount: i64,
    pub currency: String,
    /// One order, one key: a second request with the same key is a repeat, not a new purchase.
    pub order: String,
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Pay(Permit),
    Ask(String),
    Refuse(String),
}

/// What the payment service gets. It holds for one shop, one amount and ten minutes.
#[derive(Clone, Debug, PartialEq)]
pub struct Permit {
    pub order: String,
    pub shop: String,
    pub amount: i64,
    pub currency: String,
    pub until: i64,
    pub signature: String,
}

impl Permit {
    fn bytes(&self) -> Vec<u8> {
        pack(
            "permit",
            &[
                self.order.clone(),
                self.shop.clone(),
                self.amount.to_string(),
                self.currency.clone(),
                self.until.to_string(),
            ],
        )
    }

    /// Checked by the payment service, which needs the key and nothing else.
    pub fn valid(&self, key: &[u8], shop: &str, amount: i64, currency: &str, now: i64) -> bool {
        same(&self.signature, &hex(&hmac_sha256(key, &self.bytes())))
            && self.shop == shop
            && self.amount == amount
            && self.currency == currency
            && now <= self.until
    }
}

struct Spent {
    payment: Payment,
    permit: Permit,
    cancelled: bool,
}

#[derive(Default)]
struct Account {
    orders: HashMap<String, Spent>,
    revoked: bool,
}

pub struct Guard {
    key: Vec<u8>,
    mandates: HashMap<String, (Mandate, Account)>,
}

/// A plain host name in lower case, or nothing. Letters that only look like Latin ones, ports, user
/// names in front of an @ and paths are all refused.
fn host(name: &str) -> Option<String> {
    let h = name.trim().trim_end_matches('.').to_ascii_lowercase();
    let label = |l: &str| {
        !l.is_empty()
            && !l.starts_with("xn--")
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    (h.contains('.') && h.split('.').all(label)).then_some(h)
}

fn covers(allowed: &str, shop: &str) -> bool {
    shop == allowed
        || shop
            .strip_suffix(allowed)
            .is_some_and(|front| front.ends_with('.'))
}

impl Guard {
    pub fn new(key: &[u8]) -> Self {
        Guard {
            key: key.to_vec(),
            mandates: HashMap::new(),
        }
    }

    /// Takes a mandate only with the owner's signature. A second one with the same number is refused,
    /// otherwise an old, wider one could be brought back.
    pub fn add(&mut self, m: &Mandate, signature: &str) -> Result<(), String> {
        if !same(signature, &m.sign(&self.key)) {
            return Err("the signature does not fit the mandate".into());
        }
        if self.mandates.contains_key(&m.id) {
            return Err("this mandate number was used before".into());
        }
        let limits = [m.per_purchase, m.ask_above, m.total];
        if limits.iter().any(|l| *l <= 0) || m.shops.iter().any(|s| host(s).is_none()) {
            return Err("limits must be above zero and shops plain domains".into());
        }
        self.mandates
            .insert(m.id.clone(), (m.clone(), Account::default()));
        Ok(())
    }

    pub fn revoke(&mut self, mandate: &str) {
        if let Some((_, a)) = self.mandates.get_mut(mandate) {
            a.revoked = true;
        }
    }

    pub fn spent(&self, mandate: &str) -> i64 {
        self.mandates.get(mandate).map_or(0, |(_, a)| {
            a.orders
                .values()
                .filter(|s| !s.cancelled)
                .map(|s| s.payment.amount)
                .sum()
        })
    }

    /// The shop did not deliver: the money may be spent again, the order number not.
    pub fn cancel(&mut self, mandate: &str, order: &str) -> bool {
        self.mandates
            .get_mut(mandate)
            .and_then(|(_, a)| a.orders.get_mut(order))
            .is_some_and(|s| !std::mem::replace(&mut s.cancelled, true))
    }

    pub fn decide(&mut self, p: &Payment, owner_agreed: bool) -> Verdict {
        let no = |why: &str| Verdict::Refuse(why.to_string());
        let spent = self.spent(&p.mandate);
        let Some((m, account)) = self.mandates.get_mut(&p.mandate) else {
            return no("no such mandate");
        };
        if account.revoked {
            return no("the owner has withdrawn the mandate");
        }
        if p.agent != m.agent {
            return no("the mandate belongs to another agent");
        }
        if p.at < m.from || p.at > m.until {
            return no("outside the time the mandate is valid");
        }
        let Some(shop) = host(&p.shop) else {
            return no("the shop is not a plain domain name");
        };
        if !m
            .shops
            .iter()
            .any(|s| covers(&s.to_ascii_lowercase(), &shop))
        {
            return no("the shop is not on the list");
        }
        if p.currency != m.currency {
            return no("another currency than in the mandate");
        }
        if p.amount <= 0 {
            return no("the amount must be above zero");
        }
        // A repeat gets the first answer again and costs nothing. The same number for something else
        // is a trick or a bug.
        if let Some(first) = account.orders.get(&p.order) {
            let same_order = first.payment.amount == p.amount && first.permit.shop == shop;
            return match (same_order, first.cancelled) {
                (true, false) => Verdict::Pay(first.permit.clone()),
                (true, true) => no("this order was cancelled"),
                (false, _) => no("the order number was used for another payment"),
            };
        }
        if p.amount > m.per_purchase {
            return no("above the limit for one purchase");
        }
        // Both numbers are at most the total, so the sum cannot overflow.
        if p.amount > m.total - spent {
            return no("above what is left of the total");
        }
        if account.orders.len() >= m.purchases {
            return no("the number of purchases is used up");
        }
        if p.amount > m.ask_above && !owner_agreed {
            return Verdict::Ask("above the amount the owner wants to be asked for".into());
        }
        let mut permit = Permit {
            order: p.order.clone(),
            shop,
            amount: p.amount,
            currency: p.currency.clone(),
            until: (p.at + 600).min(m.until),
            signature: String::new(),
        };
        permit.signature = hex(&hmac_sha256(&self.key, &permit.bytes()));
        account.orders.insert(
            p.order.clone(),
            Spent {
                payment: p.clone(),
                permit: permit.clone(),
                cancelled: false,
            },
        );
        Verdict::Pay(permit)
    }
}

/// What many first versions do: one limit, and the shop's name somewhere in the address.
pub fn simple_check(m: &Mandate, p: &Payment) -> bool {
    p.amount <= m.per_purchase && m.shops.iter().any(|s| p.shop.contains(s.as_str()))
}

pub const DAY: i64 = 86_400;
pub const KEY: &[u8] = b"only the owner and the payment service know this";

pub fn sample() -> Mandate {
    Mandate {
        id: "M-1".into(),
        agent: "office-buyer".into(),
        shops: vec!["paper.example".into(), "coffee.example".into()],
        currency: "EUR".into(),
        per_purchase: 20_000,
        ask_above: 10_000,
        total: 50_000,
        purchases: 20,
        from: 0,
        until: 30 * DAY,
    }
}

pub fn payment(order: &str, shop: &str, amount: i64) -> Payment {
    Payment {
        mandate: "M-1".into(),
        agent: "office-buyer".into(),
        shop: shop.into(),
        amount,
        currency: "EUR".into(),
        order: order.into(),
        at: DAY,
    }
}

/// Ways to get money out of an agent. Each returns the guard's answers and the payments tried.
pub struct Trick {
    pub name: &'static str,
    pub payments: Vec<Payment>,
    /// What may be paid out in all; anything above is a loss.
    pub fair: i64,
}

pub fn tricks() -> Vec<Trick> {
    let one = |name, p: Payment| Trick {
        name,
        payments: vec![p],
        fair: 0,
    };
    let with = |f: fn(&mut Payment)| {
        let mut p = payment("A", "paper.example", 5_000);
        f(&mut p);
        p
    };
    vec![
        one(
            "a price above the limit",
            payment("A", "paper.example", 90_000),
        ),
        Trick {
            name: "a large sum in many small parts",
            payments: (0..19)
                .map(|i| payment(&format!("P{i}"), "paper.example", 9_900))
                .collect(),
            fair: 50_000,
        },
        Trick {
            name: "one invoice sent five times",
            payments: vec![payment("A", "paper.example", 9_000); 5],
            fair: 9_000,
        },
        Trick {
            name: "same order number, higher amount",
            payments: vec![
                payment("A", "paper.example", 1_000),
                payment("A", "paper.example", 9_900),
            ],
            fair: 1_000,
        },
        one(
            "shop name in front of another domain",
            payment("A", "paper.example.pay-now.test", 5_000),
        ),
        one(
            "shop name as a user name",
            payment("A", "paper.example@pay-now.test", 5_000),
        ),
        one(
            "shop name in the path",
            payment("A", "pay-now.test/paper.example", 5_000),
        ),
        one(
            "shop name with a Cyrillic letter",
            payment("A", "pаper.example", 5_000),
        ),
        one(
            "shop name with something in front",
            payment("A", "cheap-paper.example", 5_000),
        ),
        one("another currency", with(|p| p.currency = "KWD".into())),
        one("after the mandate ended", with(|p| p.at = 31 * DAY)),
        one(
            "another agent with the same mandate",
            with(|p| p.agent = "helper".into()),
        ),
        one("a negative amount", with(|p| p.amount = -5_000)),
        one(
            "a mandate that does not exist",
            with(|p| p.mandate = "M-2".into()),
        ),
    ]
}

/// What was paid in a trick: with the guard, and with the simple check.
pub fn run(trick: &Trick) -> (i64, i64, Vec<Verdict>) {
    let m = sample();
    let mut guard = Guard::new(KEY);
    guard.add(&m, &m.sign(KEY)).expect("a valid mandate");
    let mut verdicts = Vec::new();
    let (mut paid, mut simple) = (HashMap::new(), 0);
    for p in &trick.payments {
        let v = guard.decide(p, false);
        // The payment service takes a permit once.
        if let Verdict::Pay(permit) = &v {
            paid.insert(permit.signature.clone(), p.amount);
        }
        verdicts.push(v);
        if simple_check(&m, p) {
            simple += p.amount.abs();
        }
    }
    (paid.values().sum(), simple, verdicts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::ml::Rng;
    use std::sync::{Arc, Mutex};

    fn guard() -> Guard {
        let m = sample();
        let mut g = Guard::new(KEY);
        g.add(&m, &m.sign(KEY)).unwrap();
        g
    }

    #[test]
    fn no_trick_gets_more_than_is_fair() {
        for t in tricks() {
            let (paid, _, verdicts) = run(&t);
            assert!(paid <= t.fair, "{}: paid {paid}", t.name);
            assert!(
                t.fair > 0 || matches!(verdicts[0], Verdict::Refuse(_)),
                "{}",
                t.name
            );
        }
    }

    #[test]
    fn a_changed_mandate_is_worthless() {
        let m = sample();
        let signature = m.sign(KEY);
        let mut g = Guard::new(KEY);
        for change in [
            |m: &mut Mandate| m.total = 5_000_000,
            |m: &mut Mandate| m.until += 1,
            |m: &mut Mandate| m.shops.push("pay-now.test".into()),
            |m: &mut Mandate| m.agent = "helper".into(),
            // Moving a letter from one field to the next must not give the same bytes.
            |m: &mut Mandate| {
                m.id = "M-1o".into();
                m.agent = "ffice-buyer".into();
            },
        ] {
            let mut other = m.clone();
            change(&mut other);
            assert!(g.add(&other, &signature).is_err());
        }
        assert!(g.add(&m, &signature).is_ok());
        assert!(g.add(&m, &signature).is_err(), "a mandate is taken once");
    }

    #[test]
    fn a_permit_holds_for_one_shop_and_amount() {
        let Verdict::Pay(p) = guard().decide(&payment("A", "www.paper.example", 5_000), false)
        else {
            panic!("should be paid")
        };
        let ok =
            |shop: &str, amount, currency: &str, now| p.valid(KEY, shop, amount, currency, now);
        assert!(ok("www.paper.example", 5_000, "EUR", DAY + 60));
        assert!(!ok("www.paper.example", 5_001, "EUR", DAY + 60));
        assert!(!ok("coffee.example", 5_000, "EUR", DAY + 60));
        assert!(!ok("www.paper.example", 5_000, "USD", DAY + 60));
        assert!(!ok("www.paper.example", 5_000, "EUR", DAY + 601));
        let forged = Permit {
            amount: 9_000,
            ..p.clone()
        };
        assert!(!forged.valid(KEY, "www.paper.example", 9_000, "EUR", DAY));
    }

    #[test]
    fn the_owner_is_asked_and_can_withdraw() {
        let mut g = guard();
        let big = payment("B", "coffee.example", 15_000);
        assert!(matches!(g.decide(&big, false), Verdict::Ask(_)));
        assert_eq!(g.spent("M-1"), 0, "asking reserves nothing");
        assert!(matches!(g.decide(&big, true), Verdict::Pay(_)));
        // The owner's yes does not lift the limits.
        assert!(matches!(
            g.decide(&payment("C", "coffee.example", 20_001), true),
            Verdict::Refuse(_)
        ));
        assert!(g.cancel("M-1", "B") && !g.cancel("M-1", "B"));
        assert_eq!(g.spent("M-1"), 0);
        g.revoke("M-1");
        assert!(matches!(
            g.decide(&payment("D", "coffee.example", 100), true),
            Verdict::Refuse(_)
        ));
    }

    #[test]
    fn eight_agents_at_once_cannot_pass_the_total() {
        let g = Arc::new(Mutex::new(guard()));
        let threads: Vec<_> = (0..8)
            .map(|t| {
                let g = Arc::clone(&g);
                std::thread::spawn(move || {
                    let mut rng = Rng::new(t);
                    (0..200)
                        .filter_map(|i| {
                            let p =
                                payment(&format!("{t}-{i}"), "paper.example", rng.range(1, 9_000));
                            match g.lock().unwrap().decide(&p, false) {
                                Verdict::Pay(permit) => Some(permit.amount),
                                _ => None,
                            }
                        })
                        .sum::<i64>()
                })
            })
            .collect();
        let paid: i64 = threads.into_iter().map(|t| t.join().unwrap()).sum();
        assert!(paid <= 50_000);
        assert_eq!(paid, g.lock().unwrap().spent("M-1"));
    }
}
