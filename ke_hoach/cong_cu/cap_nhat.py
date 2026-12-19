"""Cập nhật trạng thái mục trong muc.txt rồi sinh lại CHECKLIST.md (dot.py → viet.py).

Gọi (chạy từ bất kỳ đâu):
  python cap_nhat.py "XEM-0.1=xong" "LOI-1.1=xong (chờ kiểm)" \
      --ghi-chu "XEM-0.1=còn lỗi luoi.rs" --bao-cao "XEM-0.1=ke_hoach/bao_cao/kiem_xuong_xem.md"
  --ghi-chu ID=      (để trống) xoá ghi chú; --bao-cao ID= xoá đường dẫn báo cáo.
  --thu              chỉ in thay đổi, không ghi gì.   --khong-sinh   sửa muc.txt nhưng không sinh lại CHECKLIST.
Trạng thái hợp lệ (gõ có dấu hoặc không dấu):
  chưa | đang | xong (chờ kiểm) | xong | chặn (chờ người dùng) | trượt | bỏ
Luật: chỉ ghi "xong" khi đã có báo cáo KIỂM ĐỘC LẬP (nên kèm --bao-cao).
"""
import argparse, os, subprocess, sys

sys.stdout.reconfigure(encoding='utf-8'); sys.stderr.reconfigure(encoding='utf-8')  # console Windows mặc định cp1252 không in được tiếng Việt
DAY = os.path.dirname(os.path.abspath(__file__))
MUC = os.path.join(DAY, 'muc.txt')
HOP_LE = ['chưa', 'đang', 'xong (chờ kiểm)', 'xong', 'chặn (chờ người dùng)', 'trượt', 'bỏ']
BI_DANH = {'chua': 'chưa', 'dang': 'đang', 'xong-cho-kiem': 'xong (chờ kiểm)', 'xong (cho kiem)': 'xong (chờ kiểm)',
           'cho-kiem': 'xong (chờ kiểm)', 'chan': 'chặn (chờ người dùng)', 'chặn': 'chặn (chờ người dùng)',
           'chan (cho nguoi dung)': 'chặn (chờ người dùng)', 'truot': 'trượt', 'bo': 'bỏ'}


def tach(cap, ten):
    """'ID=giá trị' → (ID, giá trị)."""
    if '=' not in cap:
        sys.exit(f'LỖI: {ten} phải có dạng ID=giá trị: {cap!r}')
    i, v = cap.split('=', 1)
    return i.strip(), v.strip().replace('|', '/')


def chuan_tt(v):
    v = v.strip()
    if v in HOP_LE:
        return v
    if v.lower() in BI_DANH:
        return BI_DANH[v.lower()]
    sys.exit(f'LỖI: trạng thái không hợp lệ {v!r}. Hợp lệ: {" | ".join(HOP_LE)}')


def doc():
    dong = [d.rstrip('\n') for d in open(MUC, encoding='utf-8') if d.strip()]
    ra = []
    for d in dong:
        p = d.split('|')
        p += [''] * (8 - len(p))
        ra.append(p)
    return ra


def ghi(hang):
    o = []
    for p in hang:
        p = list(p)
        while len(p) > 6 and p[-1] == '':  # bỏ cột rỗng ở đuôi → dòng không ghi chú giữ đúng 6 cột như cũ
            p.pop()
        o.append('|'.join(p) + '\n')
    open(MUC, 'w', encoding='utf-8', newline='\n').writelines(o)


def main():
    ap = argparse.ArgumentParser(description='Cập nhật trạng thái checklist')
    ap.add_argument('cap', nargs='*', help='ID=trạng thái')
    ap.add_argument('--ghi-chu', action='append', default=[], help='ID=ghi chú')
    ap.add_argument('--bao-cao', action='append', default=[], help='ID=đường dẫn báo cáo kiểm')
    ap.add_argument('--thu', action='store_true', help='chỉ in, không ghi')
    ap.add_argument('--khong-sinh', action='store_true', help='không sinh lại CHECKLIST.md')
    a = ap.parse_args()
    hang = doc()
    theo_id = {p[0]: p for p in hang}
    doi = []
    ten_cot = {5: 'trạng thái', 6: 'ghi chú', 7: 'báo cáo'}
    for cot, ds, ham in ((5, a.cap, chuan_tt), (6, a.ghi_chu, None), (7, a.bao_cao, None)):
        for cap in ds:
            i, v = tach(cap, ten_cot[cot])
            if i not in theo_id:
                sys.exit(f'LỖI: không có ID {i!r} trong muc.txt')
            v = ham(v) if ham else v
            cu = theo_id[i][cot]
            if cu != v:
                doi.append(f'{i}: [{ten_cot[cot]}] {cu!r} → {v!r}')
                theo_id[i][cot] = v
    for d in doi:
        print(d)
    print(f'{len(doi)} thay đổi')
    if a.thu or not doi:
        return
    ghi(hang)
    if a.khong_sinh:
        return
    for s in ('dot.py', 'viet.py'):
        r = subprocess.run([sys.executable, os.path.join(DAY, s)], capture_output=True, text=True, encoding='utf-8')
        if r.returncode:
            sys.exit(f'LỖI khi chạy {s}:\n{r.stderr}')
        if s == 'dot.py' and r.stdout.startswith('loi [') and not r.stdout.startswith('loi []'):
            print('CẢNH BÁO thứ tự/phụ thuộc:', r.stdout.splitlines()[0])
    print('Đã sinh lại', os.path.normpath(os.path.join(DAY, '..', 'CHECKLIST.md')))


if __name__ == '__main__':
    main()
