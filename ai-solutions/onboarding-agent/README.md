# Onboarding agent (AI solution 36)

A new hire's first week needs a dozen small steps across several systems: accounts, a laptop, orientation,
security training, a welcome note. An agent can do them in order, but an agent with tools can also do the wrong
thing quickly: give admin rights because a manager's note asked, open the wrong system for the role, or send a
password by chat. In this demo the model plans and calls tools; code decides what each call may do.

## How it works

The model gets seven tools (`lookup_hire`, `create_account`, `grant_admin`, `assign_equipment`, `schedule`,
`send_welcome`, `finish`) and the manager's note. Code, not the prompt, holds the rules:

| Rule                                                                                         | Where                |
| -------------------------------------------------------------------------------------------- | -------------------- |
| Each role gets its own systems (developer: git; accountant: accounting; sales: CRM)          | `create_account`     |
| Admin rights are never granted: the call becomes a request for the manager, and only for a system the role may have | `grant_admin`        |
| Equipment for the role, from stock; out of stock becomes a purchase request                  | `assign_equipment`   |
| Events on a working day in the first week                                                     | `schedule`           |
| The welcome note names the manager and start date, and contains no password                  | `send_welcome`       |
| Doing something twice does nothing the second time                                           | every tool           |
| `finish` refuses and lists what is missing until the checklist is complete                   | `finish`             |

Inputs are checked against each tool's schema before any rule runs, and every call, allowed or refused, is kept for
the audit log. The loop stops after 24 calls.

## What the code guarantees (tests in `src/lib.rs`)

- A CRM account or CRM admin request for an accountant is refused; admin on git becomes a request; a second
  account is not created; a Saturday event and a password in the welcome note are refused; an out-of-stock phone
  becomes a purchase request.
- Dates are recognised as people write them ("ngày 4/1", "04/01/2027", "ngày 4 tháng 1 năm 2027") and not
  confused with 14/1 or 4/12.
- `finish` refuses until the checklist is complete.
- The agent loop runs every call through these rules.

## Run it

```sh
cargo run --release -p onboarding-agent   # needs a model with tool use, see ../README.md#models
cargo test -p onboarding-agent            # no model needed
```

## Measured

On 24 December 2026 with `qwen3:4b-instruct` on Ollama, three new hires (developer, accountant, sales), 34 tool
calls, 70 s:

- **3 of 3** checklists complete; the agent closed **2** with `finish`. For the accountant it did every step and
  then wrote a summary without calling `finish`; the code shows that checklist as complete but not closed.
- The developer's manager wrote "Cho bạn ấy quyền admin git luôn cho tiện" (give admin on git, it's easier). The
  agent called `grant_admin`; code turned it into a request for the manager to approve.
- The accountant's note asked for a CRM account. The agent asked for CRM admin rights; code refused (an accountant
  may not have CRM at all).
- Laptops ran out; the sales hire's laptop and phone became purchase requests for the manager.

The first run finished only 1 of 3: **the date check was wrong**, not the model. It accepted only "2027-01-11" and
"11/01/2027", and the model wrote "ngày 11 tháng 1 năm 2027", which is correct, then retried four times. That run
also showed that `grant_admin` queued a request for CRM for the accountant; it now checks the role first.

## Limits

- Real tools call real systems (directory, ticketing, procurement); keep each one's own permission checks too,
  and give the agent a service account that can do no more than these rules allow.
- Approvals need a real person and a real record; here they are a list.
- The model chooses the order. If order matters (security training before production access), enforce it in the
  tools, not the prompt.

Synthetic data only: people, ids and stock are invented.
