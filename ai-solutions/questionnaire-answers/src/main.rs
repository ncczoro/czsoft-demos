use czai::cli::{self, Args};
use czai::date::Date;
use questionnaire_answers::{QUESTIONS, Reply, answer, candidates, entry};

fn main() {
    let args = Args::parse();
    let today = Date::parse("2026-12-28").expect("a date");
    if args.flag("--search") {
        let first = QUESTIONS
            .iter()
            .filter(|q| candidates(q.question, 1)[0].id == q.id)
            .count();
        let near = QUESTIONS
            .iter()
            .filter(|q| candidates(q.question, 5).iter().any(|a| a.id == q.id))
            .count();
        let known = QUESTIONS.iter().filter(|q| q.id != "none").count();
        println!(
            "Search alone: the right entry is first for {first} of {known} questions, among the first five for {near}."
        );
        println!(
            "It answers all {} questions that have no approved answer, wrongly.",
            QUESTIONS.len() - known
        );
        return;
    }
    let llm = cli::model_or_exit();
    println!("Model: {}\n", llm.label());
    let own = args.positional();
    let questions: Vec<(&str, Option<&str>)> = if own.is_empty() {
        let shown = if args.flag("--eval") {
            &QUESTIONS[..]
        } else {
            &QUESTIONS[16..22]
        };
        shown.iter().map(|q| (q.question, Some(q.id))).collect()
    } else {
        own.iter().map(|q| (q.as_str(), None)).collect()
    };
    let (mut right, mut wrong, mut asked, mut owned) = (0, 0, 0, 0);
    for (q, id) in &questions {
        let r = answer(llm.as_ref(), q, today).unwrap_or_else(|e| cli::fail(e));
        println!("{q}");
        let given = match &r {
            Reply::Send(id) => {
                println!("  {}", entry(id).expect("an entry").answer);
                *id
            }
            Reply::Refresh(id, who) => {
                println!(
                    "  Answer {id} was approved more than a year ago: {who} should confirm it first."
                );
                *id
            }
            Reply::Ask(who) => {
                println!("  No approved answer. {who} should write one.");
                "none"
            }
        };
        let Some(id) = id else { continue };
        match (given == *id, *id, given) {
            (true, "none", _) => owned += 1,
            (true, ..) => right += 1,
            (false, _, "none") => {
                asked += 1;
                println!("  MISSED: {id}");
            }
            (false, ..) => {
                wrong += 1;
                println!("  WRONG, should be: {id}");
            }
        }
    }
    if args.flag("--eval") {
        println!(
            "\nAnswered rightly: {right}, sent to a person though an answer existed: {asked}, wrong answer: {wrong}"
        );
        println!("Questions without an approved answer sent to a person: {owned}");
    }
}
