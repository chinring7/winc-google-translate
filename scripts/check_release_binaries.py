#!/usr/bin/env python3
"""Compare release packages with the native binaries from a GitHub Actions run.

Example:
    python3 scripts/check_release_binaries.py --tag RELEASE_TAG --run-id RUN_ID
"""

import argparse
import base64
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile
import urllib.parse
import zipfile


MANIFEST_PATH = "plugins/winc-google-translate/plugin.json"
PLATFORMS = {
    "macos-arm64": ("macos-arm64", "macos"),
    "macos-x64": ("macos-x64", "macos"),
    "linux-arm64": ("linux-arm64", "linux"),
    "linux-x64": ("linux-x64", "linux"),
    "windows-arm64": ("windows-arm64.exe", "windows"),
    "windows-x64": ("windows-x64.exe", "windows"),
}


class CheckError(Exception):
    """An error that prevents the release check from running."""


def progress(message):
    print(f"[check] {message}", flush=True)


def gh(*args, show_output=False):
    try:
        if show_output:
            subprocess.run(["gh", *args], check=True)
            return ""
        result = subprocess.run(
            ["gh", *args],
            check=True,
            capture_output=True,
            text=True,
        )
    except FileNotFoundError as error:
        raise CheckError("GitHub CLI (gh) is required.") from error
    except subprocess.CalledProcessError as error:
        detail = (error.stderr or "").strip() or (error.stdout or "").strip()
        if not detail:
            detail = f"exit code {error.returncode}"
        raise CheckError(f"gh {' '.join(args)} failed: {detail}") from error
    return result.stdout.strip()


def gh_json(*args):
    try:
        return json.loads(gh(*args))
    except json.JSONDecodeError as error:
        raise CheckError(f"gh {' '.join(args)} returned invalid JSON.") from error


def file_sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def zip_member_sha256(archive, member):
    digest = hashlib.sha256()
    with archive.open(member) as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_manifest(repo, tag):
    response = gh_json(
        "api",
        f"repos/{repo}/contents/{MANIFEST_PATH}?ref={tag}",
    )
    try:
        content = base64.b64decode(response["content"])
        return json.loads(content)
    except (KeyError, ValueError, json.JSONDecodeError) as error:
        raise CheckError(f"Could not read {MANIFEST_PATH} at {tag}.") from error


def expected_program_name(manifest, operating_system):
    command = manifest["main"]["command"][operating_system]
    return pathlib.PurePosixPath(command.replace("\\", "/")).name


def check_platform(root, manifest, tag, platform):
    raw_name, operating_system = PLATFORMS[platform]
    binary = manifest["main"]["binaries"][platform]
    archive_name = pathlib.PurePosixPath(
        urllib.parse.urlparse(binary["url"]).path
    ).name
    archive_path = root / "release" / archive_name
    raw_path = root / "workflow-artifact" / raw_name
    checksum_path = root / "workflow-artifact" / f"{raw_name}.sha256"
    problems = []

    url_path = urllib.parse.urlparse(binary["url"]).path
    if f"/releases/download/{tag}/" not in url_path:
        problems.append("manifest URL does not point to the requested release tag")

    if not raw_path.is_file():
        problems.append(f"workflow artifact is missing {raw_name}")
        raw_digest = None
    else:
        raw_digest = file_sha256(raw_path)

    if not checksum_path.is_file():
        problems.append(f"workflow artifact is missing {raw_name}.sha256")
    elif raw_digest is not None:
        fields = checksum_path.read_text(encoding="utf-8").split(maxsplit=1)
        if not fields or fields[0] != raw_digest:
            problems.append(f"{raw_name}.sha256 does not match the workflow binary")
        elif len(fields) > 1 and fields[1].strip().lstrip("*") != raw_name:
            problems.append(f"{raw_name}.sha256 names a different file")

    archive_digest = None
    packaged_digest = None
    expected_name = expected_program_name(manifest, operating_system)
    if not archive_path.is_file():
        problems.append(f"release asset is missing {archive_name}")
    else:
        archive_digest = file_sha256(archive_path)
        if archive_path.stat().st_size != binary["size"]:
            problems.append(
                f"{archive_name} size is {archive_path.stat().st_size}, "
                f"expected {binary['size']}"
            )
        if archive_digest != binary["sha256"]:
            problems.append(
                f"{archive_name} SHA-256 is {archive_digest}, "
                f"expected {binary['sha256']}"
            )
        try:
            with zipfile.ZipFile(archive_path) as archive:
                members = [
                    item
                    for item in archive.infolist()
                    if not item.is_dir()
                    and pathlib.PurePosixPath(item.filename).name == expected_name
                ]
                if len(members) != 1:
                    problems.append(
                        f"{archive_name} must contain one {expected_name}; "
                        f"found {len(members)}"
                    )
                else:
                    packaged_digest = zip_member_sha256(archive, members[0])
        except zipfile.BadZipFile:
            problems.append(f"{archive_name} is not a valid ZIP archive")

    if raw_digest is not None and packaged_digest is not None:
        if raw_digest != packaged_digest:
            problems.append(
                f"packaged program SHA-256 {packaged_digest} differs from "
                f"workflow binary SHA-256 {raw_digest}"
            )

    if problems:
        print(f"FAIL {platform}")
        for problem in problems:
            print(f"  - {problem}")
    else:
        print(
            f"PASS {platform}: workflow binary and {expected_name} match "
            f"({raw_digest})"
        )
    return not problems


def main():
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("--tag", required=True, help="GitHub release tag to check")
    parser.add_argument(
        "--run-id",
        required=True,
        help="Native programs run for the release tag's parent commit",
    )
    args = parser.parse_args()

    try:
        progress("Resolving repository and validating tag and workflow run.")
        repo = gh("repo", "view", "--json", "nameWithOwner", "--jq", ".nameWithOwner")
        tag_commit = gh_json("api", f"repos/{repo}/commits/{args.tag}")
        tag_sha = tag_commit["sha"]
        parents = tag_commit.get("parents", [])
        if not parents:
            raise CheckError(f"Tag {args.tag} points to a commit without a parent.")
        build_sha = parents[0]["sha"]
        run = gh_json(
            "run",
            "view",
            args.run_id,
            "--repo",
            repo,
            "--json",
            "headSha,workflowName,status,conclusion",
        )
        if run["workflowName"] != "Native programs":
            raise CheckError(f"Run {args.run_id} is not the Native programs workflow.")
        if run["status"] != "completed" or run["conclusion"] != "success":
            raise CheckError(f"Run {args.run_id} has not completed successfully.")
        if run["headSha"] != build_sha:
            raise CheckError(
                f"Run {args.run_id} commit {run['headSha']} does not match "
                f"tag {args.tag} parent commit {build_sha}."
            )

        progress(f"Tag commit: {tag_sha}; build run matches parent: {build_sha}.")
        progress(f"Reading {MANIFEST_PATH} from tag {args.tag}.")
        manifest = load_manifest(repo, args.tag)
        binaries = manifest.get("main", {}).get("binaries", {})
        missing = set(PLATFORMS) - set(binaries)
        if missing:
            raise CheckError(
                "Manifest is missing main.binaries entries: "
                + ", ".join(sorted(missing))
            )

        with tempfile.TemporaryDirectory(prefix="winc-release-binary-check-") as temp:
            root = pathlib.Path(temp)
            artifact_dir = root / "workflow-artifact"
            release_dir = root / "release"
            artifact_dir.mkdir()
            release_dir.mkdir()
            for index, (platform, (raw_name, _)) in enumerate(
                PLATFORMS.items(), start=1
            ):
                progress(
                    f"Downloading workflow artifact {index}/{len(PLATFORMS)}: "
                    f"{raw_name}"
                )
                gh(
                    "run",
                    "download",
                    args.run_id,
                    "--repo",
                    repo,
                    "--name",
                    raw_name,
                    "--dir",
                    str(artifact_dir),
                    show_output=True,
                )
            progress("All platform artifacts downloaded.")
            for index, platform in enumerate(PLATFORMS, start=1):
                archive_name = pathlib.PurePosixPath(
                    urllib.parse.urlparse(binaries[platform]["url"]).path
                ).name
                progress(
                    f"Downloading release archive {index}/{len(PLATFORMS)}: "
                    f"{archive_name}"
                )
                gh(
                    "release",
                    "download",
                    args.tag,
                    "--repo",
                    repo,
                    "--pattern",
                    archive_name,
                    "--dir",
                    str(release_dir),
                    show_output=True,
                )
            progress("Downloads complete; comparing each packaged executable.")
            results = []
            for platform in PLATFORMS:
                progress(f"Checking {platform}.")
                results.append(check_platform(root, manifest, args.tag, platform))
    except (CheckError, KeyError, OSError) as error:
        print(f"ERROR: {error}", file=sys.stderr)
        return 2

    passed = sum(results)
    progress(f"Finished: {passed}/{len(results)} platforms match.")
    return 0 if all(results) else 1


if __name__ == "__main__":
    sys.exit(main())
