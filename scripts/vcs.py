"""Exercise staged changes with Linux distribution VCS clients."""
from pathlib import Path
import subprocess
import sys
import tempfile

binary = Path(sys.argv[1]).resolve()
for name in ["hg", "svn", "brz"]:
    with tempfile.TemporaryDirectory() as d:
        base = Path(d)
        root = base / "work"
        if name == "svn":
            subprocess.run(["svnadmin","create",base / "repo"],check=True)
            subprocess.run(["svn","checkout",(base / "repo").as_uri(),root],check=True)
        else:
            root.mkdir()
            subprocess.run([name,"init"],cwd=root,check=True)
        (root/"setup.py").touch()
        (root/"é.txt").touch()
        subprocess.run([name,"add","setup.py","é.txt"],cwd=root,check=True)
        check = subprocess.run([binary, "check"],cwd=root,text=True,capture_output=True)
        assert check.returncode == 1 and "S001" in check.stdout and "é.txt" in check.stdout, check
        subprocess.run([binary, "check", "--ignore", "*.txt"],cwd=root,check=True)
        print("PASS", name)
