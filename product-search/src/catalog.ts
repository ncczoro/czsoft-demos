/** A synthetic catalog for an invented household goods shop. Names, prices and descriptions are made up. */

export const SHOP = 'CỬA HÀNG GIA DỤNG MẪU F (DỮ LIỆU MẪU)'

export const CATEGORIES = {
  'nha-bep': { vi: 'Nhà bếp', en: 'Kitchen' },
  'lam-mat': { vi: 'Quạt, làm mát và sưởi', en: 'Fans, cooling and heating' },
  've-sinh': { vi: 'Giặt là và vệ sinh', en: 'Laundry and cleaning' },
  'phu-kien': { vi: 'Phụ kiện điện thoại', en: 'Phone accessories' },
  'am-thanh': { vi: 'Âm thanh', en: 'Audio' },
  den: { vi: 'Đèn', en: 'Lighting' },
  'suc-khoe': { vi: 'Sức khoẻ và làm đẹp', en: 'Health and beauty' },
  'gia-dinh': { vi: 'Nhà thông minh và gia đình', en: 'Smart home and family' },
} as const

export type Category = keyof typeof CATEGORIES

export interface Product {
  id: string
  name: string
  category: Category
  price: number
  desc: string
}

type Row = [id: string, name: string, price: number, desc: string]

const ROWS: Record<Category, Row[]> = {
  'nha-bep': [
    ['noi-chien-5l', 'Nồi chiên không dầu 5 lít', 1_290_000, 'Chiên gà, khoai tây, nướng thịt mà không cần dầu. Lòng nồi chống dính, hẹn giờ 60 phút.'],
    ['noi-chien-3l', 'Nồi chiên không dầu 3,5 lít', 990_000, 'Cỡ nhỏ cho hai đến ba người, chiên và nướng không dầu.'],
    ['noi-com-18', 'Nồi cơm điện 1,8 lít', 690_000, 'Nắp gài, lòng nồi chống dính, tự giữ ấm sau khi nấu.'],
    ['noi-com-cao-tan', 'Nồi cơm điện tử cao tần 1,5 lít', 2_490_000, 'Nấu gạo lứt, cháo, hấp; nhiệt đều nhờ cao tần.'],
    ['am-sieu-toc', 'Ấm siêu tốc 1,7 lít', 290_000, 'Đun sôi nước trong vài phút, tự ngắt khi sôi.'],
    ['am-thuy-tinh', 'Ấm siêu tốc thuỷ tinh 1,8 lít', 390_000, 'Thân thuỷ tinh có đèn, nhìn thấy nước sôi.'],
    ['may-xay', 'Máy xay sinh tố 1,5 lít', 590_000, 'Xay sinh tố, đá viên, rau củ và thịt.'],
    ['may-ep-cham', 'Máy ép chậm trái cây', 2_190_000, 'Ép nước cam, táo, cà rốt; quay chậm để giữ vitamin.'],
    ['bep-tu-don', 'Bếp từ đơn', 890_000, 'Mặt kính chịu nhiệt, tám mức công suất, cần nồi đáy từ.'],
    ['bep-hong-ngoai-doi', 'Bếp hồng ngoại đôi', 3_290_000, 'Hai vùng nấu, dùng được mọi loại nồi.'],
    ['lo-vi-song', 'Lò vi sóng 20 lít', 1_590_000, 'Hâm nóng và rã đông thức ăn.'],
    ['lo-nuong', 'Lò nướng điện 30 lít', 1_890_000, 'Nướng bánh, nướng gà, có quạt đối lưu.'],
    ['chao-28', 'Chảo chống dính 28 cm', 350_000, 'Đáy từ, dùng được trên bếp từ và bếp ga.'],
    ['bo-dao', 'Bộ dao inox 5 món', 450_000, 'Dao thái, dao chặt, kéo và giá cắm dao.'],
  ],
  'lam-mat': [
    ['quat-dung', 'Quạt đứng 5 cánh', 650_000, 'Ba tốc độ gió, đầu quạt xoay, chỉnh được độ cao.'],
    ['quat-treo', 'Quạt treo tường có điều khiển', 750_000, 'Gắn tường, có điều khiển từ xa và hẹn giờ tắt.'],
    ['quat-tich-dien', 'Quạt tích điện để bàn', 490_000, 'Dùng khi mất điện, pin chạy tám giờ.'],
    ['quat-dieu-hoa', 'Quạt điều hoà hơi nước 40 lít', 3_490_000, 'Làm mát phòng bằng hơi nước, tốn ít điện hơn máy điều hoà.'],
    ['quat-mini', 'Quạt mini cầm tay sạc USB', 150_000, 'Nhỏ gọn, bỏ túi mang đi học, đi làm.'],
    ['quat-tran', 'Quạt trần 5 cánh có đèn', 2_890_000, 'Lắp trần phòng khách, kèm đèn LED và điều khiển.'],
    ['loc-khong-khi', 'Máy lọc không khí phòng 30 m²', 2_990_000, 'Lọc bụi mịn PM2.5, khói thuốc và khử mùi.'],
    ['tao-am', 'Máy tạo độ ẩm 4 lít', 690_000, 'Phun sương, giảm khô da và khô họng khi bật điều hoà.'],
    ['hut-am', 'Máy hút ẩm 12 lít mỗi ngày', 3_990_000, 'Giảm nồm ẩm, chống mốc tường và quần áo.'],
    ['quat-suoi', 'Quạt sưởi gốm', 890_000, 'Sưởi ấm phòng ngủ mùa đông, tự ngắt khi đổ.'],
    ['den-suoi', 'Đèn sưởi nhà tắm hai bóng', 690_000, 'Gắn tường nhà tắm, sưởi ấm khi tắm mùa lạnh.'],
  ],
  've-sinh': [
    ['hut-bui-cam-tay', 'Máy hút bụi cầm tay không dây', 1_990_000, 'Pin sạc, hút bụi sofa, gầm giường và ô tô.'],
    ['robot-hut-bui', 'Robot hút bụi lau nhà', 5_990_000, 'Tự hút bụi và lau nhà theo lịch, điều khiển qua điện thoại.'],
    ['hut-bui-co-day', 'Máy hút bụi có dây 2000W', 1_290_000, 'Lực hút mạnh cho nhà rộng, kèm đầu hút khe.'],
    ['cay-lau-nha', 'Cây lau nhà xoay 360 độ', 290_000, 'Thùng vắt tự xoay, bông lau thay được.'],
    ['rua-xe', 'Máy rửa xe cao áp', 1_790_000, 'Xịt rửa xe máy, ô tô, sân và tường.'],
    ['ban-la-hoi', 'Bàn là hơi nước cầm tay', 490_000, 'Là phẳng quần áo treo trên móc, không cần bàn kê.'],
    ['ban-la-kho', 'Bàn là khô', 250_000, 'Mặt đế chống dính, chỉnh nhiệt theo loại vải.'],
    ['may-say-quan-ao', 'Máy sấy quần áo 7 kg', 4_990_000, 'Sấy khô quần áo ngày mưa, nồm.'],
    ['gia-phoi', 'Giá phơi quần áo inox gấp gọn', 390_000, 'Gấp lại khi không dùng, đặt ban công.'],
    ['thung-rac', 'Thùng rác đạp chân 12 lít', 190_000, 'Nắp đậy kín mùi, đạp chân để mở.'],
    ['loc-nuoc-ro', 'Máy lọc nước RO 9 lõi', 4_590_000, 'Lọc nước máy thành nước uống trực tiếp, có vòi nóng lạnh.'],
    ['binh-xit', 'Bình xịt tưới cây 2 lít', 90_000, 'Bơm tay, chỉnh tia phun sương.'],
  ],
  'phu-kien': [
    ['sac-du-phong-10k', 'Sạc dự phòng 10.000 mAh', 390_000, 'Sạc nhanh 20W, hai cổng USB-C và USB-A, mỏng nhẹ.'],
    ['sac-du-phong-20k', 'Sạc dự phòng 20.000 mAh', 590_000, 'Sạc điện thoại được bốn đến năm lần, có màn hình báo pin.'],
    ['cu-sac-20w', 'Củ sạc nhanh USB-C 20W', 190_000, 'Sạc nhanh cho điện thoại đời mới.'],
    ['cu-sac-65w', 'Củ sạc nhanh 65W ba cổng', 590_000, 'Sạc cùng lúc laptop, máy tính bảng và điện thoại.'],
    ['cap-c-c', 'Cáp sạc USB-C sang USB-C 1 mét', 90_000, 'Bọc dù chống đứt, sạc nhanh 60W.'],
    ['cap-lightning', 'Cáp sạc Lightning 1 mét', 120_000, 'Cho điện thoại và máy tính bảng dùng cổng Lightning.'],
    ['de-sac-khong-day', 'Đế sạc không dây 15W', 290_000, 'Đặt điện thoại lên là sạc, không cần cắm dây.'],
    ['op-lung', 'Ốp lưng điện thoại chống sốc', 120_000, 'Viền dẻo, góc dày chống rơi vỡ.'],
    ['dan-cuong-luc', 'Miếng dán cường lực màn hình', 80_000, 'Kính chống trầy, chống vỡ màn hình.'],
    ['gia-do-oto', 'Giá đỡ điện thoại trên ô tô', 190_000, 'Kẹp cửa gió điều hoà, xem bản đồ khi lái xe.'],
    ['gay-selfie', 'Gậy chụp ảnh tự sướng có chân', 250_000, 'Kèm chân ba và nút bấm bluetooth, quay video du lịch.'],
    ['the-nho', 'Thẻ nhớ microSD 128 GB', 290_000, 'Lưu ảnh, video cho điện thoại và camera.'],
  ],
  'am-thanh': [
    ['tai-nghe-chong-on', 'Tai nghe không dây chống ồn', 1_490_000, 'Tai nghe bluetooth nhét tai, chống ồn chủ động, pin 30 giờ kèm hộp sạc.'],
    ['tai-nghe-the-thao', 'Tai nghe bluetooth thể thao', 590_000, 'Móc tai chắc chắn, chống mồ hôi khi chạy bộ.'],
    ['tai-nghe-chup', 'Tai nghe chụp tai có dây', 390_000, 'Âm trầm rõ, đệm tai êm, dây dài 1,5 mét.'],
    ['tai-nghe-tre-em', 'Tai nghe trẻ em giới hạn âm lượng', 350_000, 'Giới hạn 85 dB để bảo vệ tai trẻ khi học trực tuyến.'],
    ['loa-chong-nuoc', 'Loa bluetooth chống nước', 790_000, 'Chuẩn chống nước, mang đi biển, đi dã ngoại.'],
    ['loa-keo', 'Loa kéo karaoke kèm micro', 2_990_000, 'Bánh xe kéo, pin sáu giờ, hát karaoke ngoài trời.'],
    ['micro-cai-ao', 'Micro thu âm cài áo không dây', 450_000, 'Cài áo khi quay video, livestream bán hàng.'],
    ['loa-vi-tinh', 'Loa vi tính 2.1', 690_000, 'Hai loa vệ tinh và một loa siêu trầm cho máy tính.'],
    ['radio', 'Đài radio FM mini', 250_000, 'Nghe đài FM và nhạc từ thẻ nhớ, pin sạc.'],
    ['micro-karaoke', 'Bộ micro karaoke không dây đôi', 1_290_000, 'Hai micro cầm tay, bộ thu cắm vào loa hoặc tivi.'],
  ],
  den: [
    ['den-hoc', 'Đèn bàn học LED chống cận', 390_000, 'Ánh sáng không nhấp nháy, ba chế độ màu, cho trẻ học bài.'],
    ['den-ngu-cam-bien', 'Đèn ngủ cảm biến chuyển động', 150_000, 'Tự bật khi có người đi qua ban đêm, tự tắt sau 20 giây.'],
    ['bong-led-12w', 'Bóng đèn LED 12W', 45_000, 'Đui xoáy E27, ánh sáng trắng, tiết kiệm điện.'],
    ['bong-thong-minh', 'Bóng đèn thông minh đổi màu wifi', 190_000, 'Đổi màu, hẹn giờ bật tắt qua điện thoại.'],
    ['den-nang-luong', 'Đèn năng lượng mặt trời sân vườn', 450_000, 'Không cần kéo điện, tự sáng khi trời tối.'],
    ['den-pin', 'Đèn pin siêu sáng sạc USB', 190_000, 'Chiếu xa 200 mét, chống nước, sạc bằng cổng USB.'],
    ['den-khan-cap', 'Đèn tích điện khẩn cấp', 290_000, 'Tự sáng khi mất điện, dùng được sáu giờ.'],
    ['day-den', 'Dây đèn LED trang trí 10 mét', 120_000, 'Trang trí Tết, Noel, phòng ngủ và ban công.'],
    ['den-cay', 'Đèn cây đứng phòng khách', 890_000, 'Đặt cạnh sofa, chao vải, ánh sáng vàng ấm.'],
    ['den-kep', 'Đèn kẹp bàn đọc sách', 190_000, 'Kẹp vào cạnh bàn hoặc đầu giường, cổ gập linh hoạt.'],
  ],
  'suc-khoe': [
    ['may-do-huyet-ap', 'Máy đo huyết áp bắp tay', 890_000, 'Đo huyết áp và nhịp tim tại nhà, lưu 60 lần đo.'],
    ['nhiet-ke', 'Nhiệt kế điện tử hồng ngoại', 390_000, 'Đo nhiệt độ trán trong một giây, báo sốt bằng màu.'],
    ['can-suc-khoe', 'Cân sức khoẻ điện tử', 290_000, 'Cân trọng lượng cơ thể, mặt kính cường lực.'],
    ['may-massage-co', 'Máy massage cổ vai gáy', 790_000, 'Xoa bóp và chườm nóng, giảm mỏi cổ khi ngồi máy tính lâu.'],
    ['may-say-toc', 'Máy sấy tóc 2000W', 390_000, 'Hai chế độ nóng và mát, gấp gọn mang đi du lịch.'],
    ['may-uon-toc', 'Máy uốn tóc', 350_000, 'Uốn xoăn và duỗi thẳng tóc, chỉnh nhiệt.'],
    ['may-cao-rau', 'Máy cạo râu điện', 590_000, 'Ba lưỡi xoay, rửa được bằng nước, sạc USB.'],
    ['ban-chai-dien', 'Bàn chải điện sóng âm', 690_000, 'Năm chế độ chải, pin dùng 30 ngày.'],
    ['may-tam-nuoc', 'Máy tăm nước', 890_000, 'Làm sạch kẽ răng và niềng răng bằng tia nước.'],
    ['may-xong-mat', 'Máy xông mặt', 450_000, 'Xông hơi nóng làm sạch lỗ chân lông.'],
    ['may-do-duong-huyet', 'Máy đo đường huyết', 690_000, 'Đo đường huyết tại nhà cho người tiểu đường, kèm 25 que thử.'],
    ['goi-massage', 'Gối massage hồng ngoại', 590_000, 'Massage lưng và cổ trên ghế ô tô hoặc sofa.'],
  ],
  'gia-dinh': [
    ['o-cam-thong-minh', 'Ổ cắm điện thông minh wifi', 190_000, 'Bật tắt thiết bị và hẹn giờ qua điện thoại.'],
    ['o-cam-keo-dai', 'Ổ cắm kéo dài 6 lỗ 3 mét', 150_000, 'Có công tắc và cầu chì chống quá tải.'],
    ['camera-trong-nha', 'Camera an ninh trong nhà wifi', 690_000, 'Xem nhà qua điện thoại, nói chuyện hai chiều, quay đêm.'],
    ['camera-ngoai-troi', 'Camera ngoài trời chống nước', 1_290_000, 'Lắp cổng và sân, báo động khi có người lạ.'],
    ['chuong-cua', 'Chuông cửa có hình', 1_490_000, 'Thấy mặt khách trước khi mở cửa, màn hình 7 inch.'],
    ['khoa-van-tay', 'Khoá cửa vân tay', 3_990_000, 'Mở cửa bằng vân tay, mã số hoặc thẻ từ.'],
    ['binh-giu-nhiet', 'Bình giữ nhiệt inox 500 ml', 250_000, 'Giữ nóng và giữ lạnh 12 giờ, mang đi làm.'],
    ['hop-com', 'Hộp cơm giữ nhiệt cắm điện', 350_000, 'Hâm nóng cơm trưa ở văn phòng.'],
    ['binh-pha-sua', 'Máy đun nước pha sữa', 590_000, 'Giữ nước ấm 40 độ để pha sữa cho bé ban đêm.'],
    ['tiet-trung-binh-sua', 'Máy tiệt trùng bình sữa', 990_000, 'Tiệt trùng và sấy khô bình sữa cho bé bằng hơi nước.'],
    ['luu-dien-modem', 'Bộ lưu điện cho modem wifi', 490_000, 'Giữ mạng wifi chạy bốn giờ khi mất điện.'],
    ['bo-phat-wifi', 'Bộ phát wifi 6 hai băng tần', 590_000, 'Router cho nhà ba tầng, nhiều người dùng cùng lúc.'],
    ['kich-song-wifi', 'Bộ kích sóng wifi', 290_000, 'Cắm ổ điện, nối dài sóng wifi đến phòng xa.'],
  ],
}

export const PRODUCTS: Product[] = Object.entries(ROWS).flatMap(([category, rows]) =>
  rows.map(([id, name, price, desc]) => ({ id, name, category: category as Category, price, desc })),
)

/** The text a product is searched and embedded by. */
export function productText(p: Product): string {
  return `${p.name}. ${CATEGORIES[p.category].vi}. ${p.desc}`
}
