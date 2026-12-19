//! GLB tối thiểu tự dựng cho `doc.rs` (`mod doc_glb_nho;`).

use glam::{Mat4, Vec3};

/// Gom dữ liệu nhị phân + bufferView + accessor cho GLB tự dựng.
#[derive(Default)]
struct Dung {
    bin: Vec<u8>,
    view: Vec<String>,
    acc: Vec<String>,
}

impl Dung {
    fn them(&mut self, du_lieu: &[u8], so: usize, kieu_so: u32, kieu: &str, them: &str) -> usize {
        let dau = self.bin.len();
        self.bin.extend_from_slice(du_lieu);
        while self.bin.len() % 4 != 0 {
            self.bin.push(0);
        }
        self.view.push(format!(r#"{{"buffer":0,"byteOffset":{dau},"byteLength":{}}}"#, du_lieu.len()));
        self.acc.push(format!(
            r#"{{"bufferView":{},"componentType":{kieu_so},"count":{so},"type":"{kieu}"{them}}}"#,
            self.view.len() - 1
        ));
        self.acc.len() - 1
    }
    fn f32(&mut self, v: &[f32], thanh_phan: usize, kieu: &str, them: &str) -> usize {
        let b: Vec<u8> = v.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.them(&b, v.len() / thanh_phan, 5126, kieu, them)
    }
}

/// GLB tối thiểu: 1 tam giác, nút gốc không-joint dời (1,0,0), skin liệt kê CON trước CHA,
/// 2 bộ JOINTS/WEIGHTS chưa chuẩn hoá, 1 nút gạt có tên, 1 hoạt ảnh 3 mốc cách 0,5 giây.
pub fn dung_glb() -> Vec<u8> {
    let mut d = Dung::default();
    let mm = r#","min":[0,0,0],"max":[1,1,0]"#;
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", mm);
    let cs = d.them(&[0, 0, 1, 0, 2, 0], 3, 5123, "SCALAR", "");
    let j0 = d.them(&[0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], 3, 5121, "VEC4", "");
    let w0 = d.f32(&[2., 2., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.], 4, "VEC4", "");
    let j1 = d.them(&[0; 12], 3, 5121, "VEC4", "");
    let w1 = d.f32(&[0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 0., 0.], 4, "VEC4", "");
    let gat = d.f32(&[0., 0., 0., 0., 0.5, 0., 0., 0., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[0,0.5,0]"#);
    let mut ibm = Vec::new();
    for t in [[-1.0f32, -3.0, 0.0], [-1.0, -2.0, 0.0]] {
        ibm.extend_from_slice(&Mat4::from_translation(Vec3::from_array(t)).to_cols_array());
    }
    let ibm = d.f32(&ibm, 16, "MAT4", "");
    let moc = d.f32(&[0.0, 0.5, 1.0], 1, "SCALAR", r#","min":[0],"max":[1]"#);
    let con = d.f32(&[0., 1., 0., 0., 2., 0., 0., 1., 0.], 3, "VEC3", "");
    let cha = d.f32(&[0., 2., 0., 0., 2., 0., 0., 4., 0.], 3, "VEC3", "");
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0,3]}}],
"nodes":[{{"name":"goc","translation":[1,0,0],"children":[2]}},{{"name":"con","translation":[0,1,0]}},
{{"name":"cha","translation":[0,2,0],"children":[1]}},{{"name":"luoi","mesh":0,"skin":0}}],
"skins":[{{"joints":[1,2],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"extras":{{"targetNames":["cuoi"]}},"primitives":[{{"indices":{cs},
"attributes":{{"POSITION":{vt},"JOINTS_0":{j0},"WEIGHTS_0":{w0},"JOINTS_1":{j1},"WEIGHTS_1":{w1}}},
"targets":[{{"POSITION":{gat}}}]}}]}}],
"animations":[{{"name":"thu","samplers":[{{"input":{moc},"output":{con}}},{{"input":{moc},"output":{cha}}}],
"channels":[{{"sampler":0,"target":{{"node":1,"path":"translation"}}}},
{{"sampler":1,"target":{{"node":2,"path":"translation"}}}}]}}],
"buffers":[{{"byteLength":{}}}],"bufferViews":[{}],"accessors":[{}]}}"#,
        d.bin.len(),
        d.view.join(","),
        d.acc.join(",")
    );
    let mut json = json.into_bytes();
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let tong = 12 + 8 + json.len() + 8 + d.bin.len();
    let mut ra = Vec::with_capacity(tong);
    ra.extend_from_slice(b"glTF");
    ra.extend_from_slice(&2u32.to_le_bytes());
    ra.extend_from_slice(&(tong as u32).to_le_bytes());
    ra.extend_from_slice(&(json.len() as u32).to_le_bytes());
    ra.extend_from_slice(b"JSON");
    ra.extend_from_slice(&json);
    ra.extend_from_slice(&(d.bin.len() as u32).to_le_bytes());
    ra.extend_from_slice(b"BIN\0");
    ra.extend_from_slice(&d.bin);
    ra
}
