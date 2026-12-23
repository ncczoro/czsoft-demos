# One door to models for the whole company (AI solution 44)

When every team holds its own API key, nobody can say which customer data went to which model, what last month
cost by team, or who sent a whole ledger to an outside service. This demo puts one gateway in front of every
model: teams call it instead of the provider, and it applies the company's rules before anything leaves.

## How it works

For each request, in this order:

1. **Team rules**: the team must be registered, and may use only its listed models. HR's requests stay on the
   local model: if HR asks for Claude, the request goes to the local model and the reroute is recorded. Other teams
   get a refusal that lists what they may use.
2. **Masking**: personal data (names, phones, emails, ID numbers, bank accounts, addresses, birth dates) is
   replaced with tokens such as `[PHONE_1]` before the prompt goes to any model, local or not. The recognisers come
   from [pii-redactor](../pii-redactor/). Tokens in the answer are swapped back for the user; a token the model
   invented is left in place and counted.
3. **Size limit**: prompts over 20.000 tokens are refused ("send the relevant part").
4. **Cache**: an identical masked request from the same team is answered from the cache at no cost. Because the
   key is the *masked* prompt, the same question about a different customer is a cache hit, and the answer comes
   back with that customer's own details: the model never saw either customer.
5. **Budget**: before calling, the gateway prices the worst case (the prompt plus every token `max_tokens` allows)
   and refuses if that could take the team over its monthly budget. After the call it charges the estimate.
6. **Audit log**: one JSON line per request with the team, a fingerprint of the user, the model asked for and the
   model used, the decision, token counts, cost, the reason for a refusal or reroute, and how many values of each
   kind were masked. **Never the prompt or the answer.**

Prices are per million tokens (Claude Opus 5.5: $4 in, $20 out; Claude Haiku 5.5: $0.10 in, $0.50 out), converted
at a fixed setting of 26.000 đ per dollar; local models cost nothing per token. Tokens are estimated at three bytes
of text each; a production gateway reads the exact counts from the provider's `usage` field instead.

## What the code guarantees (tests in `src/lib.rs`)

- What reaches the model has tokens in place of personal data; the user gets the real values back.
- Neither the model nor the audit log sees the personal data, the prompt or the user's ID.
- HR is sent to the local model; a team asking for a model it may not use is refused; unknown teams are refused.
- A request whose worst case would overrun the budget is refused before any call; a smaller one goes through.
- Identical requests reach the model once; the same question about another customer is answered from the cache
  with that customer's details; another team's identical question does not use this team's cache.
- Prompts over the size limit are refused.

## Run it

```sh
cargo run --release -p llm-gateway                # local model through Ollama; Claude routes run as a dry run
cargo run --release -p llm-gateway -- --overhead 20000
cargo test -p llm-gateway                         # no model needed
```

After `ant auth login` (then `export ANTHROPIC_AUTH_TOKEN=$(ant auth print-credentials --access-token)`), or with
`ANTHROPIC_API_KEY` set, the Claude routes call Claude for real, with server-side fallbacks enabled. Without credentials they are a **dry run**: nothing is sent, and
the budget is charged the worst case so the figures stay on the safe side. See [Models](../README.md#models).

## Measured

On 24 December 2026, with the local model `qwen3:4b-instruct` and Claude routes as a dry run, eleven requests from
five registered teams and one unregistered one:

- **Routing**: 1 answered by the local model as asked, 2 rerouted to it and answered there (HR, and support asking
  for a model it may not use), 1 from the cache, 3 dry runs on Claude, 4 refused (a model the team may not use, a
  request whose worst case was 4.171 đ against 1.000 đ left, a 41.484-token pasted ledger, an unregistered team).
- **The cache** answered the same apology for a second customer, with the second customer's own name and phone
  number.
- **The log** held **0 of 13** planted personal values, **0 of 175** three-word phrases from the short prompts and
  **0 of 27.509** from the pasted ledger.
- **One invented token**: asked to reply to a delivery question, the local model added a `[PHONE_1]` that was not
  in the prompt. The gateway left it in place and counted it; a person sees it before the message goes out.
- **The gateway's own work** (masking, fingerprints, cache, log), timed with a model that answers instantly:
  **14 µs** per request on a cache miss, **9 µs** on a hit. The first version took 221 µs because the restore step
  compiled its pattern on every call; it is now compiled once.

## Limits

- Masking is only as good as the recognisers: a name without a cue word goes through (see pii-redactor's hard
  cases). Keep the strictest teams on the local model, as HR is here.
- Spending lives in memory. A real gateway keeps it, the cache and the log in a database, resets budgets monthly,
  and authenticates callers instead of trusting the team name they send.
- Token counts are estimates until the provider's `usage` figures are read; the exchange rate is a setting to
  update.
- For a ready-made proxy with many providers, look at [LiteLLM](https://github.com/BerriAI/litellm); this demo
  shows the rules such a gateway should enforce, in one small file you can read.

Synthetic data only: every name, number, address and ledger line is made up.
