//! Toán thuần của dòng thời gian (GD-3.5): cửa sổ nhìn (đầu + độ phóng) ↔ điểm ảnh, bắt khung, bước vạch,
//! khung khoá trước/sau. Không egui → test thẳng được.

/// Độ phóng tối đa (cửa sổ nhìn ngắn nhất = dài / PHONG_MAX).
pub const PHONG_MAX: f32 = 64.0;

/// Số liệu clip đã làm sạch — CHỖ DUY NHẤT chặn đầu vào số hỏng của dòng thời gian.
/// `dai` = 0 nghĩa là không có clip dùng được (vẽ rỗng, không phát lệnh).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoLieu {
    pub dai: f32,
    pub giay: f32,
    pub fps: f32,
}

impl SoLieu {
    /// `dai` phải hữu hạn và > 0 (NaN/vô cực/âm/0 → không clip); `giay` hỏng → 0, ép trong [0, dai];
    /// `fps` hỏng/≤ 0 → 0 (không bắt khung).
    pub fn chuan_hoa(dai: f32, giay: f32, fps: f32) -> SoLieu {
        if !(dai.is_finite() && dai > 0.0) {
            return SoLieu::default();
        }
        let giay = if giay.is_finite() { giay.clamp(0.0, dai) } else { 0.0 };
        let fps = if fps.is_finite() && fps > 0.0 { fps } else { 0.0 };
        SoLieu { dai, giay, fps }
    }

    /// Có clip dùng được không.
    pub fn co(&self) -> bool {
        self.dai > 0.0
    }
}

/// Cửa sổ đang nhìn của dòng thời gian: từ `dau` (giây), độ phóng `phong` ≥ 1 (1 = thấy cả clip).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CuaSo {
    pub dau: f32,
    pub phong: f32,
}

impl Default for CuaSo {
    fn default() -> Self {
        CuaSo { dau: 0.0, phong: 1.0 }
    }
}

impl CuaSo {
    /// Độ dài đoạn đang thấy (giây).
    pub fn tam(&self, dai: f32) -> f32 {
        dai / self.phong.clamp(1.0, PHONG_MAX)
    }

    /// Ép `phong` về [1, PHONG_MAX] và `dau` về [0, dai − tầm]; giá trị hỏng (NaN) về mặc định.
    pub fn ep(&mut self, dai: f32) {
        if !self.phong.is_finite() {
            self.phong = 1.0;
        }
        self.phong = self.phong.clamp(1.0, PHONG_MAX);
        let max = (dai - self.tam(dai)).max(0.0);
        self.dau = if self.dau.is_finite() { self.dau.clamp(0.0, max) } else { 0.0 };
    }

    /// Đổi độ phóng sang `moi`, giữ thời điểm `neo` đứng yên trên màn hình.
    pub fn phong_quanh(&mut self, moi: f32, neo: f32, dai: f32) {
        let tam = self.tam(dai);
        let ti_le = if tam > 0.0 { ((neo - self.dau) / tam).clamp(0.0, 1.0) } else { 0.0 };
        self.phong = moi;
        self.ep(dai);
        self.dau = neo - ti_le * self.tam(dai);
        self.ep(dai);
    }

    /// Hoành độ (điểm ảnh) của thời điểm `t` trên thanh [trai, trai + rong].
    pub fn x_cua(&self, t: f32, trai: f32, rong: f32, dai: f32) -> f32 {
        let tam = self.tam(dai);
        if tam > 0.0 {
            trai + (t - self.dau) / tam * rong
        } else {
            trai
        }
    }

    /// Thời điểm tại hoành độ `x`, ép trong [0, dai], bắt về khung gần nhất nếu `fps` > 0.
    pub fn giay_tai(&self, x: f32, trai: f32, rong: f32, dai: f32, fps: f32) -> f32 {
        let tam = self.tam(dai);
        let t = if rong > 0.0 { self.dau + ((x - trai) / rong).clamp(0.0, 1.0) * tam } else { self.dau };
        bat_khung(t, dai, fps)
    }

    /// Dời cửa sổ để `t` nằm trong tầm nhìn (dùng khi đang phát).
    pub fn theo(&mut self, t: f32, dai: f32) {
        let tam = self.tam(dai);
        if t < self.dau || t > self.dau + tam {
            self.dau = t - 0.1 * tam;
            self.ep(dai);
        }
    }
}

/// Ép `t` về [0, dai] và bắt về khung gần nhất (`fps` ≤ 0 hoặc hỏng = không bắt).
pub fn bat_khung(t: f32, dai: f32, fps: f32) -> f32 {
    let dai = dai.max(0.0);
    let t = if t.is_finite() { t.clamp(0.0, dai) } else { 0.0 };
    if fps.is_finite() && fps > 0.0 {
        ((t * fps).round() / fps).min(dai)
    } else {
        t
    }
}

/// Bước vạch chia (giây) sao cho hai vạch cách nhau ≥ `px_min` điểm ảnh.
pub fn buoc_vach(tam: f32, rong: f32, px_min: f32) -> f32 {
    const BUOC: [f32; 12] = [0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0];
    if tam <= 0.0 || rong <= 0.0 {
        return 1.0;
    }
    BUOC.into_iter().find(|b| b / tam * rong >= px_min).unwrap_or(tam.max(60.0))
}

/// Khung khoá gần nhất ĐỨNG TRƯỚC `t` (cách ≥ 1e-4 s).
pub fn khoa_truoc(khoa: &[f32], t: f32) -> Option<f32> {
    khoa.iter().copied().filter(|&k| k.is_finite() && k < t - 1e-4).reduce(f32::max)
}

/// Khung khoá gần nhất ĐỨNG SAU `t` (cách ≥ 1e-4 s).
pub fn khoa_sau(khoa: &[f32], t: f32) -> Option<f32> {
    khoa.iter().copied().filter(|&k| k.is_finite() && k > t + 1e-4).reduce(f32::min)
}
