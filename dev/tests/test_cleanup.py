"""Cleanup safety checks. All package, sudo, and Podman calls are faked."""

import json
import os
from pathlib import Path
import pty
import subprocess
import sys
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "cleanup-development.sh"
STUB = r'''
import json
import os
from pathlib import Path
import sys

name = Path(sys.argv[0]).name
args = sys.argv[1:]
with open(os.environ["MOCK_LOG"], "a") as log:
    log.write(json.dumps([name, *args]) + "\n")

if name == "dpkg-query":
    installed = os.environ.get("MOCK_INSTALLED", "podman:amd64,uidmap:amd64").split(",")
    if args[-1] in installed:
        print("installed", end="")
    else:
        sys.exit(1)
elif name == "apt-get":
    print(os.environ.get("MOCK_PLAN", "Remv podman [1.0]\nRemv uidmap [1.0]"))
    sys.exit(int(os.environ.get("MOCK_APT_EXIT", "0")))
elif name == "podman":
    if args[0] == "info":
        print(os.environ.get("MOCK_ROOTLESS", "true"))
    elif args[:2] == ["container", "ls"]:
        print(os.environ.get("MOCK_CONTAINERS", ""), end="")
    elif args[:2] == ["image", "exists"]:
        if "lectern-dev:video" in args[-1]:
            variable, default = "MOCK_MEDIA_IMAGE_EXISTS", "1"
        elif "lectern-dev:milestone5-pdf" in args[-1]:
            variable, default = "MOCK_PDF_IMAGE_EXISTS", "1"
        elif "lectern-dev:milestone1" in args[-1]:
            variable, default = "MOCK_WEBKIT_IMAGE_EXISTS", "1"
        elif "lectern-agent:" in args[-1]:
            variable, default = "MOCK_AGENT_IMAGE_EXISTS", "1"
        else:
            variable, default = "MOCK_IMAGE_EXISTS", "0"
        sys.exit(int(os.environ.get(variable, default)))
    elif args[:2] == ["image", "inspect"]:
        if "Labels" in args[3]:
            if "lectern-dev:video" in args[-1]:
                role = "development-media"
            elif "lectern-dev:milestone5-pdf" in args[-1]:
                role = "development-pdf"
            elif "lectern-dev:milestone1" in args[-1]:
                role = "development-webkit"
            else:
                role = "development-agent" if "lectern-agent:" in args[-1] else "development"
            print(os.environ.get("MOCK_LABELS", f"Lectern/{role}"))
        else:
            print("sha256:mock-development-image")
    elif args[:2] != ["image", "rm"]:
        raise RuntimeError(f"Unexpected Podman invocation: {args}")
elif name != "sudo":
    raise RuntimeError(f"Unexpected fake executable: {name}")
'''


@unittest.skipIf(os.geteuid() == 0, "The cleanup script intentionally refuses root execution")
class CleanupSafetyTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="lectern-cleanup-test-", dir="/tmp")
        self.addCleanup(self.temp.cleanup)
        root = Path(self.temp.name)
        self.log = root / "calls.jsonl"
        stub = root / "stub.py"
        stub.write_text(f"#!{sys.executable}\n" + STUB)
        stub.chmod(0o700)
        for name in ("dpkg-query", "apt-get", "podman", "sudo"):
            (root / name).symlink_to(stub)
        self.env = dict(os.environ, PATH=f"{root}:{os.environ['PATH']}", MOCK_LOG=str(self.log))

    def run_script(self, *args, confirmation=None, **env):
        command = ["bash", str(SCRIPT), *args]
        environment = dict(self.env, **env)
        if confirmation is None:
            return subprocess.run(command, env=environment, input="", text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=20)
        master, slave = pty.openpty()
        try:
            with subprocess.Popen(command, env=environment, stdin=slave, text=True,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as process:
                os.write(master, (confirmation + "\n").encode())
                output, _ = process.communicate(timeout=20)
                return subprocess.CompletedProcess(command, process.returncode, output)
        finally:
            os.close(master)
            os.close(slave)

    def calls(self):
        return [json.loads(line) for line in self.log.read_text().splitlines()] if self.log.exists() else []

    def assert_no_removal(self):
        for call in self.calls():
            self.assertNotEqual(call[0], "sudo", call)
            self.assertNotEqual(call[:3], ["podman", "image", "rm"], call)

    def test_default_is_preview(self):
        result = self.run_script()
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("PREVIEW ONLY", result.stdout)
        self.assert_no_removal()
        apt = next(call for call in self.calls() if call[0] == "apt-get")
        self.assertIn("--simulate", apt)
        self.assertIn("--no-auto-remove", apt)
        self.assertEqual(apt[-2:], ["podman:amd64", "uidmap:amd64"])

    def test_flatpak_preparation_packages_exclude_existing_runtime_tools(self):
        packages = ['appstream-compose', 'debugedit', 'flatpak-builder',
                    'gir1.2-flatpak-1.0', 'libappstream-compose0', 'libflatpak0', 'ostree']
        installed = ','.join(name + ':amd64' for name in packages)
        existing = 'flatpak:amd64,bubblewrap:amd64,appstream:amd64,desktop-file-utils:amd64'
        plan = '\n'.join('Remv ' + name + ' [1.0]' for name in packages)
        result = self.run_script(MOCK_INSTALLED=installed + ',' + existing, MOCK_PLAN=plan)
        self.assertEqual(result.returncode, 0, result.stdout)
        apt = next(call for call in self.calls() if call[0] == 'apt-get')
        self.assertEqual(apt[-len(packages):], [name + ':amd64' for name in packages])
        self.assert_no_removal()

    def test_unsafe_package_plans_are_rejected(self):
        for extra in ("Remv unrelated-editor [1.0]", "Remv podman:i386 [1.0]",
                      "Inst replacement [1.0]", "Conf unrelated [1.0]", "Purg podman [1.0]"):
            with self.subTest(extra=extra):
                result = self.run_script(MOCK_PLAN=f"Remv podman [1.0]\nRemv uidmap [1.0]\n{extra}")
                self.assertNotEqual(result.returncode, 0, result.stdout)
                self.assert_no_removal()

    def test_missing_removal_is_rejected(self):
        result = self.run_script(MOCK_PLAN="Remv podman [1.0]")
        self.assertNotEqual(result.returncode, 0, result.stdout)
        self.assert_no_removal()

    def test_apt_failure_is_rejected(self):
        result = self.run_script(MOCK_APT_EXIT="100")
        self.assertNotEqual(result.returncode, 0)
        self.assert_no_removal()

    def test_absent_packages_need_no_apt(self):
        result = self.run_script(MOCK_INSTALLED="")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertFalse(any(call[0] == "apt-get" for call in self.calls()))
        self.assert_no_removal()

    def test_apply_requires_terminal(self):
        result = self.run_script("--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("interactive terminal", result.stdout)
        self.assert_no_removal()

    def test_wrong_confirmation_cancels(self):
        result = self.run_script("--apply", confirmation="no")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("Cancelled", result.stdout)
        self.assert_no_removal()

    def test_confirmed_apply_only_requests_recorded_packages(self):
        result = self.run_script("--apply", confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        sudo = next(call for call in self.calls() if call[0] == "sudo")
        self.assertEqual(sudo[-2:], ["podman:amd64", "uidmap:amd64"])
        self.assertIn("--no-auto-remove", sudo)
        self.assertIn("APT::Get::Assume-Yes=false", sudo)
        self.assertNotIn("-y", sudo)

    def test_existing_container_blocks_apply(self):
        result = self.run_script("--apply", confirmation="REMOVE LECTERN DEVELOPMENT TOOLS",
                                 MOCK_CONTAINERS="container-used-elsewhere\n")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("Podman has containers", result.stdout)
        self.assert_no_removal()

    def test_wrong_image_label_blocks_cleanup(self):
        result = self.run_script("--remove-image", MOCK_LABELS="AnotherProject/development")
        self.assertNotEqual(result.returncode, 0)
        self.assert_no_removal()

    def test_optional_image_is_previewed_without_removal(self):
        result = self.run_script("--remove-image")
        self.assertEqual(result.returncode, 0, result.stdout)
        self.assertIn("Optional image removal", result.stdout)
        self.assert_no_removal()

    def test_image_removal_is_scoped_and_precedes_package_removal(self):
        result = self.run_script("--apply", "--remove-image",
                                 confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        calls = self.calls()
        image = next(call for call in calls if call[:3] == ["podman", "image", "rm"])
        self.assertEqual(image, ["podman", "image", "rm", "--no-prune", "localhost/lectern-dev:milestone0"])
        sudo = next(call for call in calls if call[0] == "sudo")
        self.assertLess(calls.index(image), calls.index(sudo))

    def test_conflicting_modes_are_rejected_in_both_orders(self):
        for arguments in (("--dry-run", "--apply"), ("--apply", "--dry-run")):
            with self.subTest(arguments=arguments):
                result = self.run_script(*arguments)
                self.assertNotEqual(result.returncode, 0)
                self.assert_no_removal()

    def test_agent_image_is_removed_before_its_base(self):
        result = self.run_script("--apply", "--remove-image", MOCK_AGENT_IMAGE_EXISTS="0",
                                 confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        removals = [call for call in self.calls() if call[:3] == ["podman", "image", "rm"]]
        self.assertEqual([call[-1] for call in removals],
                         ["localhost/lectern-agent:milestone0", "localhost/lectern-dev:milestone0"])

    def test_both_descendant_images_precede_their_shared_base(self):
        result = self.run_script("--apply", "--remove-image", MOCK_AGENT_IMAGE_EXISTS="0",
                                 MOCK_WEBKIT_IMAGE_EXISTS="0",
                                 confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        removals = [call[-1] for call in self.calls() if call[:3] == ["podman", "image", "rm"]]
        self.assertEqual(removals, ["localhost/lectern-dev:milestone1",
                                   "localhost/lectern-agent:milestone0", "localhost/lectern-dev:milestone0"])

    def test_pdf_image_precedes_webkit_and_preserves_shared_base_order(self):
        result = self.run_script("--apply", "--remove-image", MOCK_PDF_IMAGE_EXISTS="0",
                                 MOCK_WEBKIT_IMAGE_EXISTS="0", MOCK_AGENT_IMAGE_EXISTS="0",
                                 confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        removals = [call[-1] for call in self.calls() if call[:3] == ["podman", "image", "rm"]]
        self.assertEqual(removals, ["localhost/lectern-dev:milestone5-pdf", "localhost/lectern-dev:milestone1",
                                   "localhost/lectern-agent:milestone0", "localhost/lectern-dev:milestone0"])

    def test_media_image_precedes_pdf_parent_and_preserves_shared_base(self):
        result = self.run_script("--apply", "--remove-image", MOCK_MEDIA_IMAGE_EXISTS="0", MOCK_PDF_IMAGE_EXISTS="0",
                                 MOCK_WEBKIT_IMAGE_EXISTS="0", MOCK_AGENT_IMAGE_EXISTS="0",
                                 confirmation="REMOVE LECTERN DEVELOPMENT TOOLS")
        self.assertEqual(result.returncode, 0, result.stdout)
        removals = [call[-1] for call in self.calls() if call[:3] == ["podman", "image", "rm"]]
        self.assertEqual(removals, ["localhost/lectern-dev:video", "localhost/lectern-dev:milestone5-pdf", "localhost/lectern-dev:milestone1",
                                   "localhost/lectern-agent:milestone0", "localhost/lectern-dev:milestone0"])


if __name__ == "__main__":
    unittest.main()
