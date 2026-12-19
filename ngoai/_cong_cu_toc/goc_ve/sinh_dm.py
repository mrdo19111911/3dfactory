"""Sinh danh muc thu (dm_goc / dm_sac / dm_mem, kem chan_toc.toml), tep du an (mau toc co dinh + Bo cong so) va kich ban
goc Sau. Dung: python -I sinh_dm.py <thu muc goc_ve>"""
import json, os, re, shutil, sys

X = 'D:/single-person-v4/xuong/'
KIEU = [('mh_elvs_50s_updo', 'Búi cao cổ điển'), ('mh_elvs_maxwell_hair', 'Nam gai đỏ'),
        ('mh_toigo_inverted_bob_with_bangs', 'Bob xéo có mái'), ('mh_littleright_bobcut_hair', 'Bob tròn đỏ'),
        ('mh_punkduck_alpha7_long2', 'Dài thẳng sợi mảnh'), ('mh_long01', 'Dài thẳng'), ('mh_bob02', 'Bob sọc')]
MAU_TOC = [0.10, 0.05, 0.025]  # tuyen tinh, giong nhau o ca 4 o (bo yeu to mau_goc phu thuoc alpha cua anh_tu_tep)


def dm(goc, ten, duoi):
    d = os.path.join(goc, 'dm_' + ten)
    os.makedirs(d, exist_ok=True)
    s = open(X + 'toc_tep/danh_muc.toml', encoding='utf-8').read()
    if duoi:
        for i, _ in KIEU:
            cu = 'tep = "xuong/ngoai/makehuman_toc/glb_khop_v2/%s.glb"' % i
            assert s.count(cu) == 1, i
            s = s.replace(cu, 'tep = "xuong/_log/dot_1812i/goc_ve/glb/%s_%s.glb"' % (i, duoi))
    open(os.path.join(d, 'danh_muc.toml'), 'w', encoding='utf-8', newline='\n').write(s)
    shutil.copyfile(X + 'toc_tep/chan_toc.toml', os.path.join(d, 'chan_toc.toml'))


def du_an(goc):
    p = X + '_log/dot_1812h/thu_an/nha_b/.xuong/tu_luu/tu_luu_001797620445591_000001.xuong.json'
    j = json.load(open(p, encoding='utf-8'))
    j['toc'] = None
    j['do_mac'] = ['bo_cong_so']
    j['ngoai_hinh']['mau_toc'] = MAU_TOC
    json.dump(j, open(os.path.join(goc, 'du_an_thu.xuong.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)


def kb(goc, o):
    a = os.path.join(goc, 'anh').replace('\\', '/')
    d = ['cho_xong 600', 'the Tóc', 'cho 2']
    for i, t in KIEU:
        d += ['bam ' + t, 'cho_xong 300', 'cho 2', 'bam Sau', 'cho 1.5', 'chup %s/%s_%s_S.png' % (a, o, i)]
    open(os.path.join(goc, 'kb_%s.txt' % o), 'w', encoding='utf-8', newline='\n').write('\n'.join(d + ['thoat']) + '\n')


if __name__ == '__main__':
    g = sys.argv[1]
    os.makedirs(os.path.join(g, 'anh'), exist_ok=True)
    for t, du in (('goc', None), ('sac', 'sac'), ('mem', 'mem')):
        dm(g, t, du)
    du_an(g)
    for o in ('g_goc', 'g_sac', 'h_goc', 'h_mem'):
        kb(g, o)
