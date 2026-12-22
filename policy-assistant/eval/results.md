# Evaluation results

Run on 2026-12-22 · qwen3:4b-instruct and bge-m3 via Ollama · Apple M2 · Node v24.24.0

- Retrieval: expected page among the 4 sections shown to the model for **19 of 19** answerable questions
- Answers: correct fact with a cited source for **19 of 19**
- Out-of-scope: said the handbook does not cover it for **3 of 3**
- Time per question: median **1.3 s**, slowest 2.4 s

| | Question | Right page retrieved | Answer | ms |
| --- | --- | --- | --- | --- |
| ✅ | Làm 6 năm thì được bao nhiêu ngày phép năm? | yes | Làm 6 năm thì được 15 ngày phép năm. [1] | 1551 |
| ✅ | Phép năm chưa dùng hết có được chuyển sang năm sau không? | yes | Có, phép năm chưa dùng hết được chuyển sang năm sau tối đa 5 ngày [1]. | 1425 |
| ✅ | Đi công tác Đà Nẵng thì khách sạn tối đa bao nhiêu một đêm? | yes | Tối đa 900.000 đồng mỗi đêm tại các tỉnh, thành phố khác, trong đó Đà Nẵng là tỉnh, thành phố khác [1]. | 1665 |
| ✅ | Phụ cấp công tác nước ngoài mỗi ngày là bao nhiêu? | yes | Phụ cấp công tác nước ngoài mỗi ngày là 50 USD mỗi ngày [1]. | 1340 |
| ✅ | Tôi muốn tạm ứng 30 triệu thì ai duyệt? | yes | Tôi muốn tạm ứng 30 triệu thì Giám đốc tài chính duyệt. [1] | 667 |
| ✅ | Sau chuyến công tác bao lâu phải quyết toán tạm ứng? | yes | Sau chuyến công tác phải quyết toán tạm ứng trong vòng 7 ngày làm việc sau khi kết thúc chuyến công tác [1]. | 1638 |
| ✅ | Hoá đơn ghi sai mã số thuế công ty có được thanh toán không? | yes | Không, hoá đơn ghi sai mã số thuế công ty không được thanh toán [1]. | 849 |
| ✅ | Mua máy chiếu 25 triệu cần mấy báo giá? | yes | Cần ít nhất 3 báo giá. [1] | 549 |
| ✅ | Đơn mua 60 triệu thì ai phê duyệt? | yes | Tổng giám đốc phê duyệt. [1] | 952 |
| ✅ | Có được dán dữ liệu khách hàng vào chatbot công cộng không? | yes | Không được dán dữ liệu khách hàng vào chatbot công cộng. Dữ liệu khách hàng là thông tin Mật, và không được dán vào công cụ AI bên ngoài công ty như các chatbot công cộng [1]. Thông tin Mật thuộc nhóm thông tin cần bảo vệ nghiêm ngặt [2]. | 2423 |
| ✅ | Làm việc từ xa tối đa mấy ngày một tuần? | yes | Làm việc từ xa tối đa 2 ngày một tuần [1]. | 1217 |
| ✅ | Nhân viên thử việc có được làm việc từ xa không? | yes | Không, nhân viên thử việc không được làm việc từ xa [1]. | 1155 |
| ✅ | Ngân sách đào tạo mỗi năm của một nhân viên là bao nhiêu? | yes | Ngân sách đào tạo mỗi năm của một nhân viên là 6.000.000 đồng [1]. | 1790 |
| ✅ | Làm mất laptop thì phải báo trong bao lâu? | yes | Phải báo trong vòng 24 giờ [1]. | 1370 |
| ✅ | Kết hôn được nghỉ mấy ngày có lương? | yes | Kết hôn được nghỉ 3 ngày có lương [1]. | 841 |
| ✅ | How many days a week can I work from home? | yes | You can work from home up to 2 days a week. [1] | 1294 |
| ✅ | What is the hotel limit per night in Ho Chi Minh City? | yes | The hotel limit per night in Ho Chi Minh City is 1.200.000 đồng [1]. | 1775 |
| ✅ | Who approves a purchase of 15 million VND? | yes | The Director of Finance approves a purchase of 15 million VND. [1] | 1055 |
| ✅ | How soon must I report a lost laptop? | yes | You must report a lost laptop within 24 hours to the IT department [1]. | 918 |
| ✅ | Công ty có hỗ trợ tiền gửi xe không? | – | Tài liệu không đề cập. | 1334 |
| ✅ | Is there a gym membership benefit? | – | The documents do not mention this. | 1168 |
| ✅ | Lương tháng 13 được trả khi nào? | – | Tài liệu không đề cập. | 397 |
