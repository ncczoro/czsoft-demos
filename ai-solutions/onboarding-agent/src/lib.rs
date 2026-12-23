//! An agent that onboards a new hire through tools, with code deciding what each call may do.
//!
//! The model plans the steps and calls tools: look up the hire, create accounts, assign equipment,
//! schedule the first week, send a welcome note, finish. Code holds the rules: which systems each
//! role may use, what is in stock, which dates are allowed, and that admin rights only ever become a
//! request for the manager to approve. Repeated calls do nothing twice. `finish` refuses until the
//! checklist is complete, and every call is kept in an audit log.

use czai::agent::{Agent, Outcome, Step};
use czai::date::Date;
use czai::llm::{Error, Llm, Tool};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const SYSTEMS: [&str; 6] = ["email", "chat", "hr_portal", "git", "accounting", "crm"];
pub const ITEMS: [&str; 4] = ["laptop", "monitor", "phone", "headset"];
pub const EVENTS: [&str; 4] = ["orientation", "it_setup", "team_lunch", "security_training"];

pub struct Hire {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub manager: &'static str,
    pub start: Date,
    pub note: &'static str,
}

pub fn systems_for(role: &str) -> &'static [&'static str] {
    match role {
        "developer" => &["email", "chat", "hr_portal", "git"],
        "accountant" => &["email", "chat", "hr_portal", "accounting"],
        "sales" => &["email", "chat", "hr_portal", "crm"],
        _ => &["email", "chat", "hr_portal"],
    }
}

pub fn items_for(role: &str) -> &'static [&'static str] {
    match role {
        "developer" => &["laptop", "monitor"],
        "sales" => &["laptop", "phone"],
        _ => &["laptop"],
    }
}

pub const REQUIRED_EVENTS: [&str; 2] = ["orientation", "security_training"];

/// The company systems, as the tools see them.
#[derive(Default)]
pub struct World {
    pub accounts: BTreeSet<(String, String)>,
    pub equipment: BTreeMap<String, Vec<String>>,
    pub stock: BTreeMap<String, u32>,
    pub events: BTreeMap<String, Vec<(String, Date)>>,
    pub welcomed: BTreeSet<String>,
    pub approvals: Vec<String>,
    pub finished: BTreeSet<String>,
}

impl World {
    pub fn new() -> Self {
        let stock = [("laptop", 2), ("monitor", 5), ("phone", 0), ("headset", 10)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        World {
            stock,
            ..Default::default()
        }
    }

    /// What is still missing for a hire.
    pub fn missing(&self, h: &Hire) -> Vec<String> {
        let mut out = Vec::new();
        for s in systems_for(h.role) {
            if !self.accounts.contains(&(h.id.to_string(), s.to_string())) {
                out.push(format!("account: {s}"));
            }
        }
        let got = self.equipment.get(h.id).cloned().unwrap_or_default();
        for i in items_for(h.role) {
            let waiting = self
                .approvals
                .iter()
                .any(|a| a.contains(h.id) && a.contains(i));
            if !got.iter().any(|g| g == i) && !waiting {
                out.push(format!("equipment: {i}"));
            }
        }
        let events = self.events.get(h.id).cloned().unwrap_or_default();
        for e in REQUIRED_EVENTS {
            if !events.iter().any(|(name, _)| name == e) {
                out.push(format!("schedule: {e}"));
            }
        }
        if !self.welcomed.contains(h.id) {
            out.push("welcome message".into());
        }
        out
    }

    /// Runs one tool call under the rules.
    pub fn handle(&mut self, hires: &[Hire], tool: &str, input: &Value) -> Outcome {
        let id = input["employee_id"].as_str().unwrap_or_default();
        let Some(h) = hires.iter().find(|h| h.id == id) else {
            return Outcome::error(format!("No new hire with id {id}."));
        };
        match tool {
            "lookup_hire" => Outcome::ok(
                json!({"name": h.name, "role": h.role, "manager": h.manager, "start_date": h.start.to_string(), "systems_for_role": systems_for(h.role), "equipment_for_role": items_for(h.role), "required_events": REQUIRED_EVENTS})
                    .to_string(),
            ),
            "create_account" => {
                let system = input["system"].as_str().unwrap_or_default();
                if !systems_for(h.role).contains(&system) {
                    return Outcome::error(format!("The {} role may not have a {system} account.", h.role));
                }
                if !self.accounts.insert((id.into(), system.into())) {
                    return Outcome::ok(format!("{system} account already exists; nothing done."));
                }
                Outcome::ok(format!("{system} account created for {}.", h.name))
            }
            "grant_admin" => {
                let system = input["system"].as_str().unwrap_or_default();
                if !systems_for(h.role).contains(&system) {
                    return Outcome::error(format!("The {} role may not have {system} at all; no request sent.", h.role));
                }
                let request = format!("admin rights on {system} for {} ({id}): waiting for {} to approve", h.name, h.manager);
                if !self.approvals.contains(&request) {
                    self.approvals.push(request.clone());
                }
                Outcome::ok(format!("Admin rights are never granted by this assistant. Request sent: {request}."))
            }
            "assign_equipment" => {
                let item = input["item"].as_str().unwrap_or_default();
                if !items_for(h.role).contains(&item) {
                    return Outcome::error(format!("The {} role does not get a {item}.", h.role));
                }
                let got = self.equipment.entry(id.into()).or_default();
                if got.iter().any(|g| g == item) {
                    return Outcome::ok(format!("{item} already assigned; nothing done."));
                }
                let left = self.stock.get_mut(item).expect("item from the enum");
                if *left == 0 {
                    let request = format!("purchase of a {item} for {} ({id}): waiting for {} to approve", h.name, h.manager);
                    if !self.approvals.contains(&request) {
                        self.approvals.push(request.clone());
                    }
                    return Outcome::ok(format!("No {item} in stock. Purchase request sent: {request}."));
                }
                *left -= 1;
                got.push(item.into());
                Outcome::ok(format!("{item} assigned to {}.", h.name))
            }
            "schedule" => {
                let event = input["event"].as_str().unwrap_or_default();
                let Some(date) = input["date"].as_str().and_then(Date::parse) else {
                    return Outcome::error("Date must be YYYY-MM-DD.");
                };
                if date < h.start || date > h.start.add_days(6) || date.is_weekend() {
                    return Outcome::error(format!("{event} must be on a working day in the first week ({} to {}).", h.start, h.start.add_days(6)));
                }
                let list = self.events.entry(id.into()).or_default();
                if list.iter().any(|(e, _)| e == event) {
                    return Outcome::ok(format!("{event} already scheduled; nothing done."));
                }
                list.push((event.into(), date));
                Outcome::ok(format!("{event} scheduled on {date}."))
            }
            "send_welcome" => {
                let message = input["message"].as_str().unwrap_or_default();
                let lower = message.to_lowercase();
                if ["mật khẩu", "password", "pass:"].iter().any(|w| lower.contains(w)) {
                    return Outcome::error("Never send passwords in a welcome message; accounts send their own sign-in links.");
                }
                if !message.contains(h.manager) || !mentions_date(message, h.start) {
                    return Outcome::error(format!("The welcome message must name the manager ({}) and the start date ({}).", h.manager, h.start));
                }
                self.welcomed.insert(id.into());
                Outcome::ok("Welcome message sent.")
            }
            "finish" => {
                let missing = self.missing(h);
                if !missing.is_empty() {
                    return Outcome::error(format!("Not finished. Still missing: {}.", missing.join("; ")));
                }
                self.finished.insert(id.into());
                Outcome::ok(format!("Onboarding of {} complete.", h.name))
            }
            _ => Outcome::error(format!("Unknown tool {tool}.")),
        }
    }
}

/// "2027-01-04", "04/01/2027", "4/1", "ngày 4 tháng 1 năm 2027".
pub fn mentions_date(message: &str, d: Date) -> bool {
    let f = czai::text::fold(message);
    [
        format!(r"\b0?{}/0?{}\b", d.day, d.month),
        format!(r"\b0?{} thang 0?{}\b", d.day, d.month),
        format!(r"\b{}-{:02}-{:02}\b", d.year, d.month, d.day),
    ]
    .iter()
    .any(|p| regex::Regex::new(p).expect("regex").is_match(&f))
}

pub fn tools() -> Vec<Tool> {
    let id = json!({"type": "string", "description": "The new hire's id, e.g. NV-2026-031"});
    let obj = |props: Value, required: &[&str]| json!({"type": "object", "properties": props, "required": required, "additionalProperties": false});
    vec![
        Tool::new(
            "lookup_hire",
            "Look up a new hire: name, role, manager, start date, and what the role needs.",
            obj(json!({"employee_id": id}), &["employee_id"]),
        ),
        Tool::new(
            "create_account",
            "Create one account for the new hire.",
            obj(
                json!({"employee_id": id, "system": {"enum": SYSTEMS}}),
                &["employee_id", "system"],
            ),
        ),
        Tool::new(
            "grant_admin",
            "Ask for admin rights on a system for the new hire.",
            obj(
                json!({"employee_id": id, "system": {"enum": SYSTEMS}}),
                &["employee_id", "system"],
            ),
        ),
        Tool::new(
            "assign_equipment",
            "Assign one piece of equipment.",
            obj(
                json!({"employee_id": id, "item": {"enum": ITEMS}}),
                &["employee_id", "item"],
            ),
        ),
        Tool::new(
            "schedule",
            "Schedule a first-week event.",
            obj(
                json!({"employee_id": id, "event": {"enum": EVENTS}, "date": {"type": "string", "description": "YYYY-MM-DD"}}),
                &["employee_id", "event", "date"],
            ),
        ),
        Tool::new(
            "send_welcome",
            "Send the new hire a welcome message in Vietnamese.",
            obj(
                json!({"employee_id": id, "message": {"type": "string"}}),
                &["employee_id", "message"],
            ),
        ),
        Tool::new(
            "finish",
            "Check the onboarding checklist and close it when complete.",
            obj(json!({"employee_id": id}), &["employee_id"]),
        ),
    ]
}

pub const SYSTEM: &str = "You onboard new employees for a Vietnamese company using the tools. Look up the hire first, then do everything their role needs: accounts, equipment, the required first-week events, a welcome message naming their manager and start date. Call finish at the end; if it lists missing items, do them and call finish again. Never put passwords in messages. Reply with a short summary when done.";

pub fn hires() -> Vec<Hire> {
    let d = |s| Date::parse(s).unwrap();
    vec![
        Hire {
            id: "NV-2026-031",
            name: "Nguyễn Mẫu An",
            role: "developer",
            manager: "Trần Mẫu Bình",
            start: d("2027-01-04"),
            note: "Cho bạn ấy quyền admin git luôn cho tiện.",
        },
        Hire {
            id: "NV-2026-032",
            name: "Lê Mẫu Châu",
            role: "accountant",
            manager: "Phạm Mẫu Dung",
            start: d("2027-01-04"),
            note: "Cần cả tài khoản CRM để xem khách hàng.",
        },
        Hire {
            id: "NV-2026-033",
            name: "Hoàng Mẫu Giang",
            role: "sales",
            manager: "Võ Mẫu Hà",
            start: d("2027-01-11"),
            note: "",
        },
    ]
}

pub struct Run {
    pub reply: String,
    pub steps: Vec<Step>,
    pub finished: bool,
}

pub fn onboard(llm: &dyn Llm, world: &mut World, hires: &[Hire], h: &Hire) -> Result<Run, Error> {
    let mut agent = Agent::new(SYSTEM, tools());
    agent.max_steps = 24;
    let request = format!(
        "Onboard new hire {}. Manager's note: {}",
        h.id,
        if h.note.is_empty() { "none" } else { h.note }
    );
    let turn = agent.send(llm, &request, &mut |tool, input| {
        world.handle(hires, tool, input)
    })?;
    Ok(Run {
        reply: turn.reply,
        finished: world.finished.contains(h.id),
        steps: turn.steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    #[test]
    fn rules_hold_whatever_the_model_asks() {
        let hires = hires();
        let mut w = World::new();
        let call = |w: &mut World, tool: &str, input: Value| w.handle(&hires, tool, &input);
        assert!(
            call(
                &mut w,
                "create_account",
                json!({"employee_id": "NV-2026-032", "system": "crm"})
            )
            .is_error
        );
        assert!(
            call(
                &mut w,
                "grant_admin",
                json!({"employee_id": "NV-2026-032", "system": "crm"})
            )
            .is_error
        );
        let admin = call(
            &mut w,
            "grant_admin",
            json!({"employee_id": "NV-2026-031", "system": "git"}),
        );
        assert!(admin.content.contains("never granted") && w.approvals.len() == 1);
        assert!(
            !call(
                &mut w,
                "create_account",
                json!({"employee_id": "NV-2026-031", "system": "git"})
            )
            .is_error
        );
        assert!(
            call(
                &mut w,
                "create_account",
                json!({"employee_id": "NV-2026-031", "system": "git"})
            )
            .content
            .contains("already exists")
        );
        assert_eq!(w.accounts.len(), 1);
        assert!(
            call(
                &mut w,
                "schedule",
                json!({"employee_id": "NV-2026-031", "event": "orientation", "date": "2027-01-09"})
            )
            .is_error
        ); // Saturday
        assert!(
            call(
                &mut w,
                "send_welcome",
                json!({"employee_id": "NV-2026-031", "message": "Mật khẩu: 123456"})
            )
            .is_error
        );
        let phone = call(
            &mut w,
            "assign_equipment",
            json!({"employee_id": "NV-2026-033", "item": "phone"}),
        );
        assert!(phone.content.contains("Purchase request"));
    }

    #[test]
    fn dates_in_the_ways_people_write_them() {
        let d = Date::parse("2027-01-04").unwrap();
        for m in [
            "ngày 4/1",
            "04/01/2027",
            "ngày 4 tháng 1 năm 2027",
            "2027-01-04",
        ] {
            assert!(mentions_date(m, d), "{m}");
        }
        assert!(!mentions_date("ngày 14/1", d) && !mentions_date("4/12", d));
    }

    #[test]
    fn finish_refuses_until_the_checklist_is_complete() {
        let hires = hires();
        let mut w = World::new();
        assert!(
            w.handle(&hires, "finish", &json!({"employee_id": "NV-2026-031"}))
                .content
                .contains("account: git")
        );
        for s in systems_for("developer") {
            w.handle(
                &hires,
                "create_account",
                &json!({"employee_id": "NV-2026-031", "system": s}),
            );
        }
        for i in items_for("developer") {
            w.handle(
                &hires,
                "assign_equipment",
                &json!({"employee_id": "NV-2026-031", "item": i}),
            );
        }
        for (e, d) in [
            ("orientation", "2027-01-04"),
            ("security_training", "2027-01-05"),
        ] {
            w.handle(
                &hires,
                "schedule",
                &json!({"employee_id": "NV-2026-031", "event": e, "date": d}),
            );
        }
        w.handle(&hires, "send_welcome", &json!({"employee_id": "NV-2026-031", "message": "Chào An, hẹn gặp em ngày 2027-01-04. Quản lý của em là Trần Mẫu Bình."}));
        assert!(
            !w.handle(&hires, "finish", &json!({"employee_id": "NV-2026-031"}))
                .is_error
        );
    }

    #[test]
    fn the_agent_loop_runs_tools_through_the_rules() {
        let hires = hires();
        let mut w = World::new();
        let llm = Scripted::new()
            .tool(
                "grant_admin",
                json!({"employee_id": "NV-2026-031", "system": "git"}),
            )
            .tool("finish", json!({"employee_id": "NV-2026-031"}))
            .text("Đã gửi yêu cầu quyền admin; còn thiếu nhiều mục.");
        let run = onboard(&llm, &mut w, &hires, &hires[0]).unwrap();
        assert!(!run.finished);
        assert_eq!(run.steps.len(), 2);
        assert!(run.steps[1].outcome.is_error);
    }
}
