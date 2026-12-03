"""Stage a Zed development extension against a local ECML parser snapshot."""

import os
import re
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path


def main() -> None:
    tools_dir = Path(__file__).resolve().parent
    zed_dir = tools_dir / "zed"
    manifest = (zed_dir / "extension.toml").read_text(encoding="utf-8")
    grammar_path = tomllib.loads(manifest)["grammars"]["ecml"]["path"]

    tmp_dir = tools_dir.parents[1] / "tmp"
    tmp_dir.mkdir(exist_ok=True)
    dev_dir = Path(tempfile.mkdtemp(prefix="ecml-zed-", dir=tmp_dir))
    grammar_repo = dev_dir / "grammar"
    extension_dir = dev_dir / "extension"

    # Zed checks out a Git revision when building a grammar. Snapshot the
    # generated parser so developers can test it before committing or pushing.
    shutil.copytree(
        tools_dir / "tree-sitter-ecml" / "src", grammar_repo / grammar_path / "src"
    )

    def git(*args: str) -> str:
        return subprocess.check_output(
            ["git", *args], cwd=grammar_repo, text=True
        ).strip()

    git("init", "--quiet")
    git("add", "--", grammar_path)
    git(
        "-c",
        "user.name=ECML Development",
        "-c",
        "user.email=ecml-dev@example.invalid",
        "-c",
        "commit.gpgSign=false",
        "-c",
        f"core.hooksPath={os.devnull}",
        "commit",
        "--quiet",
        "-m",
        "Snapshot ECML parser for Zed",
    )
    revision = git("rev-parse", "HEAD")

    shutil.copytree(zed_dir / "languages", extension_dir / "languages")
    shutil.copyfile(zed_dir / "LICENSE", extension_dir / "LICENSE")

    # Keep the extension's own repository URL and any later manifest sections.
    header, section_header, rest = manifest.partition("[grammars.ecml]\n")
    grammar, next_section, footer = rest.partition("\n[")
    grammar = re.sub(
        r"(?m)^repository\s*=.*$", f'repository = "{grammar_repo.as_uri()}"', grammar
    )
    grammar = re.sub(r"(?m)^rev\s*=.*$", f'rev = "{revision}"', grammar)
    (extension_dir / "extension.toml").write_text(
        header + section_header + grammar + next_section + footer, encoding="utf-8"
    )
    print(extension_dir)


if __name__ == "__main__":
    main()
