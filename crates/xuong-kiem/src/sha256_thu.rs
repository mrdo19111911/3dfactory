//! Test SHA-256: vector chuẩn FIPS, chia khối bất kỳ, so `certutil` (test `#[ignore]`), đo tốc độ.

use super::*;

#[test]
fn vector_chuan() {
    assert_eq!(bam_byte(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(bam_byte(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert_eq!(
        bam_byte(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    let trieu = vec![b'a'; 1_000_000];
    assert_eq!(bam_byte(&trieu), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
}

#[test]
fn chia_manh_bat_ky_ra_cung_ket_qua() {
    let d: Vec<u8> = (0..5000u32).map(|i| (i * 31 + 7) as u8).collect();
    let chuan = bam_byte(&d);
    for buoc in [1usize, 3, 55, 56, 57, 63, 64, 65, 127, 1000] {
        let mut s = Sha256::new();
        for c in d.chunks(buoc) {
            s.cap_nhat(c);
        }
        assert_eq!(hex(&s.xong()), chuan, "bước {buoc}");
    }
    // Ranh giới đệm 55/56/64 byte (độ dài làm tròn).
    for n in [55usize, 56, 63, 64, 119, 120] {
        let mut s = Sha256::new();
        s.cap_nhat(&d[..n]);
        assert_eq!(hex(&s.xong()).len(), 64);
    }
}

#[test]
fn bam_tep_nho() {
    let p = std::env::temp_dir().join("xuong_kiem_sha_abc.txt");
    std::fs::write(&p, b"abc").unwrap();
    assert_eq!(bam_tep(&p).unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

/// So vài file thật với `certutil -hashfile <f> SHA256` của Windows + đo tốc độ (nên chạy `--release`).
#[test]
#[ignore = "cần certutil (Windows) và file thật; chạy tay: cargo test -p xuong-kiem sha256 -- --ignored --nocapture"]
fn so_certutil_va_do_toc_do() {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut ung_vien = vec![goc.join("Cargo.lock"), goc.join("vang/xuat/gia.glb"), goc.join("vang/xuat/ng_g1_k12_s8_2cd.npz")];
    ung_vien.retain(|p| p.is_file());
    assert!(!ung_vien.is_empty());
    let (mut byte, mut giay) = (0u64, 0.0);
    for p in &ung_vien {
        let t = std::time::Instant::now();
        let mine = bam_tep(p).unwrap();
        giay += t.elapsed().as_secs_f64();
        byte += std::fs::metadata(p).unwrap().len();
        let ra = std::process::Command::new("certutil").args(["-hashfile", &p.to_string_lossy(), "SHA256"]).output().unwrap();
        let chu = String::from_utf8_lossy(&ra.stdout).to_string();
        let ct = chu.lines().nth(1).unwrap_or("").replace(' ', "").to_lowercase();
        assert_eq!(mine, ct, "{}", p.display());
        println!("khớp certutil: {}", p.display());
    }
    println!("DO sha256_mb_s={:.1}", byte as f64 / 1e6 / giay.max(1e-9));
}
