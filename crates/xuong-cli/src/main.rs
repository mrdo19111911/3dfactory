//! Lệnh `xuong`: cửa vào cho người dùng. File này CHỈ khai module và gọi `ung_dung::chay_chinh`.

mod cua_so;
mod doi_so;
mod doi_so_ds;
mod in_ra;
mod kho;
mod khung_rs;
mod kieu;
mod lenh_kiem;
mod lenh_chay;
mod lenh_liet_ke;
mod lenh_luong;
mod lenh_xuat;
mod ung_dung;
mod xem;

#[cfg(test)]
mod thu_chay;
#[cfg(test)]
mod thu_doi_so;
#[cfg(test)]
mod thu_luong;

fn main() {
    let ds: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(ung_dung::chay_chinh(&ds));
}
