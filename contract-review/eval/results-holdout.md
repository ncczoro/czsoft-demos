# Results: holdout

8 contracts, 13 terms each. Model: qwen3:4b-instruct, temperature 0. Run 2026-12-22.

- **Terms right:** 99/104 (95%)
- **Contracts with exactly the right checklist flags:** 6/8 (75%)
- **Quotes found word for word in the contract and about the right term:** 79/84 (94%)
- **Time per contract:** median 21.5 s, slowest 24.0 s

| Term | Right |
| --- | --- |
| supplier | 8/8 |
| contract_value | 8/8 |
| vat_included | 6/8 |
| payment_days | 8/8 |
| deposit_percent | 7/8 |
| duration_months | 7/8 |
| auto_renewal | 8/8 |
| notice_days | 7/8 |
| penalty_percent | 8/8 |
| liability_cap_percent | 8/8 |
| dispute | 8/8 |
| confidentiality | 8/8 |
| warranty_months | 8/8 |

## Misses

- **holdout/01.md**
  - notice_days: got null, expected 90
  - notice_days: quote not about this term: "Bên B thông báo lịch bảo trì định kỳ cho Bên A trước 3 ngày."
  - flags: got [approval, confidentiality, dispute, penalty, renewal], expected [approval, confidentiality, dispute, penalty]
- **holdout/03.md**
  - payment_days: quote not about this term: "Bên B xuất hoá đơn GTGT trong vòng 5 ngày làm việc sau khi nghiệm thu."
  - deposit_percent: got 0, expected 40
  - flags: got [approval, liability, payment], expected [approval, deposit, liability, payment]
- **holdout/04.md**
  - vat_included: got true, expected null
  - notice_days: quote not about this term: "Bên B thông báo lịch bảo trì định kỳ cho Bên A trước 3 ngày."
- **holdout/05.md**
  - payment_days: quote not about this term: "Bên B xuất hoá đơn GTGT trong vòng 5 ngày làm việc sau khi nghiệm thu."
- **holdout/07.md**
  - vat_included: got false, expected null
  - notice_days: quote not about this term: "Bên B thông báo lịch bảo trì định kỳ cho Bên A trước 3 ngày."
- **holdout/08.md**
  - duration_months: got 24, expected 12
