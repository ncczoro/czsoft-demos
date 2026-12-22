# Evaluation results: holdout

Run on 2026-12-22 · qwen3:4b-instruct and bge-m3 via Ollama · Apple M2 · Node v24.24.0

- Retrieval: expected page among the 4 sections shown to the model for **10 of 10** answerable questions
- Answers: correct fact with a cited source for **10 of 10**
- Out-of-scope: said the handbook does not cover it for **2 of 2**
- Time per question: median **1.7 s**, slowest 4.5 s

| | Question | Right page retrieved | Answer | ms |
| --- | --- | --- | --- | --- |
| ✅ | Nghỉ ốm 3 ngày có cần giấy tờ gì không? | yes | Có, nghỉ ốm 3 ngày cần giấy của cơ sở y tế [1]. | 1797 |
| ✅ | Đi taxi trong thành phố có được công ty thanh toán không? | yes | Có được công ty thanh toán nếu có hoá đơn hoặc biên nhận điện tử [1]. | 1930 |
| ✅ | Chưa quyết toán khoản tạm ứng cũ thì có tạm ứng tiếp được không? | yes | Không, chưa quyết toán khoản cũ thì không được tạm ứng khoản mới [1]. | 1537 |
| ✅ | Mật khẩu phải dài ít nhất bao nhiêu ký tự? | yes | Mật khẩu phải dài ít nhất 12 ký tự [1]. | 1625 |
| ✅ | Máy tính xách tay được thay mới sau mấy năm? | yes | Máy tính xách tay được thay mới sau 4 năm sử dụng [1]. | 1890 |
| ✅ | Học khoá 25 triệu thì có phải cam kết làm việc không? | yes | Có, học khoá 25 triệu thì phải cam kết làm việc. Theo quy định [1], khoá học có học phí trên 20.000.000 đồng đi kèm cam kết làm việc 12 tháng sau khi hoàn thành [1]. Vì 25.000.000 đồng > 20.000.000 đồng, nên đáp án là có [1]. | 4543 |
| ✅ | Mua văn phòng phẩm 8 triệu thì ai duyệt? | yes | Trưởng bộ phận duyệt [1]. | 850 |
| ✅ | How far in advance must I register 3 days of leave? | yes | You must register at least 3 days in advance for 3 days of leave. [1] | 1556 |
| ✅ | What is the daily allowance for domestic business trips? | yes | The daily allowance for domestic business trips is 300.000 đồng per day [1]. | 1706 |
| ✅ | Can I read work email on my personal phone? | yes | Yes, you can read work emails on your personal phone if you have installed the device management application provided by the IT department [1]. | 1689 |
| ✅ | Công ty có xe đưa đón nhân viên không? | – | Tài liệu không đề cập. | 875 |
| ✅ | Do employees get stock options? | – | The documents do not mention this. | 1047 |
