# Viết CHECKLIST.md từ kq.json (do dot.py sinh). Gọi: python viet.py [thư mục kq.json] [tệp ra]
# Mặc định: thư mục của script và ../CHECKLIST.md. Phần "Ghi chú ngoài bảng" lấy từ ngoai_bang.md (nếu có).
import json, sys, os, collections, datetime
_DAY = os.path.dirname(os.path.abspath(__file__))
D = sys.argv[1] if len(sys.argv) > 1 else _DAY
RA = sys.argv[2] if len(sys.argv) > 2 else os.path.join(_DAY, '..', 'CHECKLIST.md')
j = json.load(open(D + '/kq.json', encoding='utf-8'))
kq, dot, muc, thu_tu = j['kq'], j['dot'], j['muc'], j['thu_tu']
NHOM = {'LOI': '01', 'NGUON': '01', 'GHEP': '—', 'DA': '02', 'DONG': '03', 'MAT': '04', 'TOC': '05', 'VAI': '05',
        'XEM': '06', 'GD': '06', 'XUAT': '07', 'KIEM': '07'}
TEP = {'01': '01_loi_nguon.md', '02': '02_da.md', '03': '03_chuyen_dong.md', '04': '04_mat.md',
       '05': '05_toc_vai.md', '06': '06_xem_giao_dien.md', '07': '07_xuat_kiem.md', '—': 'file này'}
TRAN = 6  # subagent tối đa mỗi subchat
mien = lambda i: i.split('-')[0]
def la_xong(t): return t.startswith('xong')
o = []
w = o.append
w('# CHECKLIST — xưởng dựng người bằng Rust (bản gộp)\n')
w('Đây là file chính để duyệt và theo dõi. Chi tiết từng mục (file sở hữu, tiêu chuẩn đầy đủ) nằm trong file miền;')
w('kiến trúc + quyết định mâu thuẫn: `KIEN_TRUC.md`; câu hỏi cho người dùng: `CAU_HOI.md`; luật subchat: `00_subchat.md`.')
w('Chỉ phiên điều phối sửa cột trạng thái. "xong (chờ kiểm)" = đã làm, chưa có biên bản kiểm độc lập.\n')
# 0. dòng cập nhật + đếm theo trạng thái (mọi mục, kể cả bỏ)
TT = ['xong', 'xong (chờ kiểm)', 'đang', 'chưa', 'chặn (chờ người dùng)', 'trượt', 'bỏ']
dem = collections.Counter(muc[i]['tt'] for i in thu_tu)
w(f"Cập nhật lần cuối: {datetime.datetime.now():%Y-%m-%d %H:%M} (sinh bằng `ke_hoach/cong_cu/`, xem README ở đó).\n")
cot = [t for t in TT if dem[t] or t in TT[:4]]  # 4 trạng thái chính luôn hiện; còn lại hiện khi có
w('| trạng thái | ' + ' | '.join(cot) + ' | tổng |')
w('|---' * (len(cot) + 2) + '|')
w('| số mục | ' + ' | '.join(str(dem[t]) for t in cot) + f' | {len(thu_tu)} |')
la = [t for t in dem if t not in TT]
if la:
    w('\nTrạng thái lạ (cần sửa): ' + ', '.join(f'{t} ({dem[t]})' for t in la))
w('')
# 1. bảng tổng
w('## 1. Bảng tổng theo miền\n')
w('| miền | số mục | xong | đang | chưa | bỏ/gộp | agent song song tối đa | file chi tiết |')
w('|---|---|---|---|---|---|---|---|')
tong = collections.Counter()
for m in ['GHEP', 'LOI', 'NGUON', 'DA', 'DONG', 'MAT', 'TOC', 'VAI', 'XEM', 'GD', 'XUAT', 'KIEM']:
    ds = [i for i in thu_tu if mien(i) == m]
    c = collections.Counter()
    for i in ds:
        t = muc[i]['tt']
        c['bo' if t == 'bỏ' else 'xong' if la_xong(t) else 'dang' if t.startswith('đang') else 'chua'] += 1
    theo = collections.Counter(dot[i] for i in ds if dot[i] >= 0)
    toi_da = min(max(theo.values()) if theo else 0, TRAN)
    con = len(ds) - c['bo']
    tong.update(c); tong['so'] += con
    w(f"| {m} | {con} | {c['xong']} | {c['dang']} | {c['chua']} | {c['bo']} | {toi_da} | `{TEP[NHOM[m]]}` |")
w(f"| **Tổng** | **{tong['so']}** | **{tong['xong']}** | **{tong['dang']}** | **{tong['chua']}** | {tong['bo']} | — | — |\n")
w(f"Số đợt toàn cục: {kq['so_dot']} (đợt 0 … {kq['so_dot'] - 1}). Agent song song tối đa = 6 mỗi subchat (luật `00_subchat.md`);")
w('cột trên đã chặn trần 6.\n')
# 2. đợt
w('## 2. Các đợt toàn cục\n')
w('Luật chung cho mọi đợt:')
w('- **Mở đợt N** khi cổng đợt N−1 đạt. Tăng tốc được phép: mục của đợt N mà MỌI phụ thuộc đã có biên bản "dat" thì')
w('  chạy sớm nếu subchat còn chỗ (đợt chỉ là mốc kiểm, không phải hàng rào cứng).')
w('- **Cổng chung của đợt**: (1) mọi mục của đợt có biên bản `xuong/kiem/bien_ban/<ID>.toml` = "dat" (agent kiểm độc lập);')
w('  (2) phiên điều phối chạy MỘT lần `cargo test --workspace` xanh; (3) từ đợt 3: `xuong-kiem co` sạch (tệp ≤ 300 dòng,')
w('  hàm ≤ 100 dòng, lib.rs chỉ khai báo) và `xuong-kiem cong --muc <ID của đợt>` in 100 % ĐẠT.')
w('- **Build**: một thư mục build chung `xuong/target` (cargo khoá thư mục khi build → các lệnh xếp hàng). Mỗi subchat')
w('  tối đa 2 agent chạy cargo cùng lúc, chỉ `cargo check/test -p <crate mình>`. Giảm nghẽn: viết xong cả mục rồi mới')
w('  build; `cargo check` trước `cargo test`; đo `--release` chỉ khi chốt đợt; agent Python (sinh golden) và agent tài')
w('  liệu không tính vào hạn mức cargo. Thực tế ≈ 4–6 lệnh cargo chạy thật cùng lúc là trần có ích.\n')
# Cổng riêng gắn theo MỤC NEO (không theo số đợt): khi mục xong, các đợt dồn lên mà chữ vẫn đúng đợt.
# neo: (điều kiện mở thêm — chỉ hiện khi mục điều kiện chưa xong, mục điều kiện, cổng riêng)
NEO = {
 'LOI-3.1': ('LOI-0.1 làm trước (workspace `crates/*`)', 'LOI-0.1',
             '`cargo metadata` thấy mọi crate; `cargo check -p xuong-kieu`; `python xuong/vang_py/chung.py --tu_thu` → OK; `xuong-vang` test qua; các script `sinh_*` Python chạy ≤ thời hạn ghi ở mục'),
 'KIEM-1.8': ('`xuong-kieu` có ĐỦ chữ ký (LOI-1.1)', 'LOI-1.1',
              'mỗi crate khung: `cargo test -p <crate>` xanh với dữ liệu giả; `xuong-kiem co` (KIEM-1.8) chạy được'),
 'XEM-1.4': ('', '', 'như luật chung; thêm: 4 ảnh XEM-1.1 chụp lại qua `xuong-ve` lệch ≤ 0,1 %'),
 'KIEM-1.10': ('', '', 'như luật chung; `xuong-kiem cong --mien <mien>` chạy được cho 7 file cổng'),
 'LOI-3.4': ('', '', '`XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-kieu` (LOI-3.4) qua — lõi khớp Python; NGUON-4.5 golden ≤ 1e-5 m'),
 'XUAT-2.11': ('', '', 'XUAT-2.11 khứ hồi ≤ 0,05 mm; DA-3.15 in bảng cổng da'),
 'GD-7.1': ('', '', 'GD-7.1 mở người mặc định ≤ 3 s; XUAT-3.8 kiem-vrm 0 lỗi; DA-1.8 có bảng so sánh'),
 'DONG-4.5': ('', '', 'DONG-4.5 đủ 7 động tác; MAT-5.x mỗi vùng đạt ngưỡng `bien_do.rs`'),
 'DONG-8.1': ('', '', 'DONG-8.1 mọi động tác PASS trên khung thật; VAI-3.5 bảng 3 bộ thật'),
 'TOC-3.8': ('', '', 'TOC-3.8 tóc 0 xuyên > 3 mm; VAI-3.6 ≥ 22/27 bộ đạt'),
}
def dac(k, ds):
    them, cong = [], []
    for i in ds:
        if i in NEO:
            t, dieu_kien, c = NEO[i]
            if t and not la_xong(muc[dieu_kien]['tt']):
                them.append(t)
            for x in c.split('; '):
                if x not in cong:
                    cong.append(x)
    if k == 0:
        dk = '— (đợt đầu).' + (' ' + '; '.join(them) + '.' if them else '')
    else:
        dk = f'cổng đợt {k - 1} đạt' + ('; ' + '; '.join(them) if them else '') + '.'
    return dk, '; '.join(cong) if cong else 'như luật chung'
for k, ds in kq['dot'].items():
    k = int(k)
    theo = collections.defaultdict(list)
    for i in ds:
        theo[NHOM[mien(i)]].append(i)
    so_agent = sum(min(len(v), TRAN) for v in theo.values())
    dk, cong = dac(k, ds)
    w(f'### Đợt {k} — {len(ds)} mục, tối đa {so_agent} agent cùng lúc')
    w(f'- Mở khi: {dk}')
    w(f'- Cổng riêng: {cong}.')
    for g in sorted(theo):
        w(f"- [{g}] {', '.join(theo[g])}")
    w('')
sd = lambda i: str(dot[i]) if dot[i] >= 0 else '—'  # '—' = mục đã xong
w(f"Chuỗi trong cùng đợt (một agent làm lần lượt): đợt {sd('MAT-0.1')}: MAT-0.1 → MAT-0.2, KIEM-1.2 → KIEM-1.8; đợt {sd('TOC-0.1')}:")
w(f"TOC-0.1 → TOC-0.2 → TOC-0.3, VAI-0.1 → VAI-0.2; đợt {sd('LOI-3.1')}: LOI-1.1 và LOI-3.1 chạy ngay sau LOI-0.1.\n")
# 3. đường găng
w('## 3. Đường găng (chuỗi quyết định tổng thời gian; trọng số S = 1, M = 2, L = 4)\n')
w(' → '.join(kq['duong']) + f"  (tổng {kq['dai']} đơn vị)\n")
w('Nghĩa là: MẶT là đường dài nhất (cần dữ liệu mặt NGUON-7.1 → 83 xương → lớp xương phim → 8 vùng → khớp L3 →')
w('hình sửa → trộn → viseme). Để rút ngắn: (1) giao NGUON-7.1 sớm nhất có thể ở đợt 3; (2) các vùng MAT-5.x được viết')
w('trên đầu giả ngay từ đợt 2 (chỉ CHẠY tiêu chuẩn thật khi MAT-4.4 xong); (3) MAT-6.1/6.3 (cỡ L) chia sẵn file theo vùng.\n')
# 4. mốc
w('## 4. Mốc người dùng nhìn thấy được\n')
w('| mốc | thấy gì | đợt | cổng pass |')
w('|---|---|---|---|')
MOC = [
 ('M0', 'Lõi Rust khớp bản Python (bảng so in ra)', 'LOI-3.4', '`XUONG_VANG_BAT_BUOC=1 cargo test -p xuong-kieu` qua'),
 ('M1', 'Cửa sổ mới vẽ người (crate xuong-ve) giống bản cũ', 'XEM-2.1', 'ảnh trong/ngoài cửa sổ lệch ≤ 0,1 %'),
 ('M2', 'Xuất GLB, mở lại được', 'XUAT-2.11', 'khứ hồi ≤ 0,05 mm mọi khung'),
 ('M3', 'Bảng số "da gập khuỷu/gối/vai" chạy tự động', 'DA-3.15', 'đúng số nền ± 1e-4; kết luận ĐẠT N'),
 ('M4', 'Kéo thanh trượt — người đổi ngay trong cửa sổ', 'GD-7.1', 'mở ≤ 3 s; lưới đổi ≤ 50 ms khi kéo (GD-2.3)'),
 ('M5', 'Xuất VRM mở được', 'XUAT-3.8', '`kiem-vrm` 0 lỗi trên người thật'),
 ('M6', 'Người thật đi / chạy / ngồi, chân không trượt', 'DONG-8.1', 'mọi động tác PASS; trượt ≤ 1 mm'),
 ('M7', 'Mặc được một cái áo (3 bộ thật)', 'VAI-3.5', 'bảng xuyên/giãn; 0 đỉnh xuyên thân hiển thị'),
 ('M8', 'Tóc lắc không xuyên đầu/cổ/vai', 'TOC-3.8', '6 tư thế: 0 đỉnh xuyên > 3 mm'),
 ('M9', 'Mặt đủ 52 nút ARKit', 'MAT-7.1', '52/52 núm; ≤ 1,5 ms/khung'),
 ('M10', 'Bản phát hành Windows chạy ở máy sạch', 'XUAT-7.2', 'zip ≤ 60 MB; luồng người → GLB + kiem-vrm 0 lỗi'),
 ('M11', 'Cổng toàn dự án xanh', 'KIEM-4.2', 'mục "xong" 100 % ĐẠT, ≤ 15 phút'),
]
for a, b, i, c in MOC:
    w(f'| {a} | {b} | {sd(i)} ({i}) | {c} |')
w('')
# 5. bảng đầy đủ
w('## 5. Bảng mọi mục (rút gọn; đủ cột ở file miền)\n')
w('Mục GHEP (phiên điều phối, không có file miền) — file sở hữu: GHEP-0.2 `bo_xuong/_thu/soi_py/` (chép từ')
w('`scratchpad\\soi\\`, `scratchpad\\kiem\\`); GHEP-0.3 `xuong/vang/CHOT_PYTHON.md`. LOI-0.1 sở hữu `xuong/Cargo.toml` gốc (duy nhất).\n')
w('| ID | việc | tiêu chuẩn pass (rút gọn) | phụ thuộc | cỡ | đợt | trạng thái |')
w('|---|---|---|---|---|---|---|')
for i in thu_tu:
    m = muc[i]
    d = '—' if dot[i] < 0 else str(dot[i])
    dep = ', '.join(m['dep']) if m['dep'] else '—'
    if len(m['dep']) > 6:
        dep = ', '.join(m['dep'][:5]) + f" … (+{len(m['dep']) - 5})"
    o_tt = m['tt'] + (f"; {m['gc']}" if m.get('gc') else '') + (f" (kiểm: `{m['bc']}`)" if m.get('bc') else '')
    w(f"| {i} | {m['viec']} | {m['pass_']} | {dep} | {m['co']} | {d} | {o_tt} |")
_NB = os.path.join(_DAY, 'ngoai_bang.md')
if os.path.exists(_NB):
    nd = open(_NB, encoding='utf-8').read().strip()
    if nd:
        w('\n## 6. Ghi chú ngoài bảng (việc không có ID riêng)\n')
        w(nd)
open(RA, 'w', encoding='utf-8', newline='\n').write('\n'.join(o) + '\n')
print(len(o), 'dong')
