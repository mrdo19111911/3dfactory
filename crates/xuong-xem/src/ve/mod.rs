//! Cửa sổ + máy quay + bộ vẽ wgpu + egui. Chỉ nhận lưới đã tính xong qua `kieu::KhungHinh` rồi vẽ.
//!   cua_so    — cửa sổ winit, vòng sự kiện, chuột → máy quay
//!   vong      — một khung hình (egui → khung → GPU → hiện), chế độ kiểm tự động
//!   thiet_bi  — thiết bị wgpu, mặt vẽ, ảnh MSAA + độ sâu
//!   canh      — cảnh 3D: hằng chung, ống dẫn, thứ tự vẽ      ong_dan — dựng ống dẫn
//!   luoi      — bộ đệm lưới da + cạnh khung dây              duong   — đường màu (xương, sàn)
//!   may_quay  — máy quay quỹ đạo (thuần toán; may_quay_can = cận mặt)              giao_dien — ghép egui
//!   chup      — chụp khung hình ra PNG/BMP/PPM
//!   tat_dinh  — đọc bộ biến môi trường chụp (hàm thuần)   dong_ho — dt mỗi khung, khi nào thoát/chụp
//!
//! Biến môi trường (KIEN_TRUC §5 #9; không đặt biến nào = hành vi cũ; sai cú pháp = cảnh báo stderr + bỏ qua):
//!   XUONG_XEM_THOAT_SAU=<giây> | <n>k   tự đóng sau ngần ấy giây, hoặc đúng sau khung thứ n (`30k`).
//!                                       Có XUONG_XEM_DT thì giây là thời gian GIẢ LẬP: n = ⌈giây / dt⌉ khung.
//!   XUONG_XEM_CHUP=<file .png/.bmp/.ppm>    chụp khung cuối (khung n ở trên) rồi thoát; không hẹn thoát thì chụp ở
//!                                       khung 60 rồi chạy tiếp. Ảnh là vùng vẽ của cửa sổ (cả bảng nếu có).
//!   XUONG_XEM_DT=<giây> | <a>/<b>       mỗi khung (kể cả khung đầu) tiến đúng dt thay cho đồng hồ thật.
//!   XUONG_XEM_GIAY=<t>                  đặt hoạt ảnh tại t giây và DỪNG phát (ảnh = tư thế tại t); nạp lại vẫn giữ t.
//!   XUONG_XEM_GOC=truoc|ben|sau|can_mat đặt máy quay (như nút góc nhìn) ngay khi có lưới, không cần chuột.
//!   XUONG_XEM_CO=<W>x<H>                cỡ vùng vẽ theo điểm ảnh VẬT LÝ (không theo DPI), khoá đổi cỡ; ảnh = W×H.
//!   XUONG_XEM_AN_BANG=1                 không vẽ bảng egui (vùng 3D = cả cửa sổ).
//!   XUONG_XEM_AN_CUA_SO=1               cửa sổ ẩn (không hiện lên màn hình); khung tự vẽ trong vòng sự kiện.
//!   XUONG_XEM_KHONG_VSYNC=1             tắt vsync để đo tốc độ (có biến là tắt).
//! Chụp tất định (hai lần chạy ra cùng từng byte, cùng máy cùng mã): đặt DT + GIAY + THOAT_SAU (giây hoặc `<n>k`)
//!   + AN_BANG + CO, ví dụ `XUONG_XEM_DT=1/60 XUONG_XEM_GIAY=0.25 XUONG_XEM_THOAT_SAU=10k`. Mọi thứ còn lại theo
//!   số khung: ảnh chụp ở đúng khung n, tư thế đứng yên tại t, máy quay đặt ở khung đầu có lưới.

mod canh;
mod chup;
mod cua_so;
mod dong_ho;
mod duong;
mod giao_dien;
mod luoi;
pub mod may_quay;
mod may_quay_can;
mod ong_dan;
pub mod tat_dinh;
mod thiet_bi;
mod vong;

use crate::kieu::UngDung;

/// Mở cửa sổ và chạy tới khi người dùng đóng. Mỗi khung hình: gọi `giao_dien`, rồi `khung`, rồi vẽ.
pub fn chay(ung_dung: Box<dyn UngDung>) -> Result<(), String> {
    cua_so::chay(ung_dung)
}
