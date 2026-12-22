# Results: contracts

12 contracts, 13 terms each. Model: qwen3:4b-instruct, temperature 0. Run 2026-12-22.

- **Terms right:** 156/156 (100%)
- **Contracts with exactly the right checklist flags:** 12/12 (100%)
- **Quotes found word for word in the contract and about the right term:** 135/137 (99%)
- **Time per contract:** median 22.0 s, slowest 24.5 s

| Term | Right |
| --- | --- |
| supplier | 12/12 |
| contract_value | 12/12 |
| vat_included | 12/12 |
| payment_days | 12/12 |
| deposit_percent | 12/12 |
| duration_months | 12/12 |
| auto_renewal | 12/12 |
| notice_days | 12/12 |
| penalty_percent | 12/12 |
| liability_cap_percent | 12/12 |
| dispute | 12/12 |
| confidentiality | 12/12 |
| warranty_months | 12/12 |

## Misses

- **tuning/04.md**
  - notice_days: quote not about this term: "Bên B thông báo lịch bảo trì định kỳ cho Bên A trước 3 ngày."
- **tuning/11.md**
  - payment_days: quote not about this term: "Bên B xuất hoá đơn GTGT trong vòng 5 ngày làm việc sau khi nghiệm thu."
