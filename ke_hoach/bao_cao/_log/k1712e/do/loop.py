import os, subprocess, sys, time
V = os.path.dirname(os.path.abspath(__file__)); os.chdir(V)
R = r'D:\single-person-v4\xuong\target\release'
EX = {'old': R + r'\xuong-app-1712d.exe', 'new': R + r'\xuong-app-1712e.exe'}
HAN = {'D': 60, 'F5': 70}
def sh(c): return subprocess.run(c, capture_output=True, text=True, errors='replace', shell=True).stdout
for r in range(1, 3):
    for c in ('F5', 'D'):
        for x in (('old', 'new') if r % 2 else ('new', 'old')):
            ten = f'{c}_{x}_{r}'
            while any(k in sh('tasklist').lower() for k in ('cargo.exe', 'rustc.exe')): time.sleep(5)
            cpu = sh('wmic cpu get loadpercentage').split()[-1]
            p = subprocess.run([sys.executable, 'do.py', ten, EX[x], f'{c}.kb.txt', str(HAN[c])], capture_output=True, text=True)
            print(time.strftime('%H:%M:%S'), ten, 'cpu_truoc', cpu, p.stdout.strip()[-60:], flush=True)
print('XONG', flush=True)
