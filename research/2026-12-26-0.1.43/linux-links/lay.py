import os, sys
class Fixture:
    def __init__(self, root):
        self.root = root
    def lay(self):
        os.chdir(self.root)
        for name in os.listdir("."):
            if name.startswith(("copy-", "attribute-copy")):
                os.remove(name)
        if os.path.exists("target.txt"):
            return
        open("target.txt", "w").write("x")
        os.mkdir("real-folder"); open("real-folder/inner.txt", "w").write("in")
        for count in (39, 40, 41, 42):
            os.mkdir(f"chain-{count}")
            os.symlink("../target.txt", f"chain-{count}/link-1")
            for step in range(2, count + 1):
                os.symlink(f"link-{step - 1}", f"chain-{count}/link-{step}")
            os.symlink("../real-folder", f"chain-{count}/dir-1")
            for step in range(2, count + 1):
                os.symlink(f"dir-{step - 1}", f"chain-{count}/dir-{step}")
            os.symlink(f"chain-{count}/dir-{count}", f"folder-{count}")
        open("with-attribute.txt", "w").write("attribute")
        os.setxattr("with-attribute.txt", "user.k", b"v")
Fixture(sys.argv[1]).lay()
