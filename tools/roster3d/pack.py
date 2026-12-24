import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / 'retarget'))
from gltf_math import compact, load_glb, save_glb

for path in sys.argv[1:]:
    doc, binary = compact(*load_glb(path))
    save_glb(path, doc, binary)
    print(path, len(binary) // 1024, 'KB')
