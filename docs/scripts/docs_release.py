"""Build published versions from tags with editorial corrections from this checkout."""
import json
import io
import tarfile
import os
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]


def run(*args, cwd=ROOT, **kwargs):
    return subprocess.run(args, cwd=cwd, check=True, **kwargs)


def build():
    repository = os.environ['GH_REPO']
    tags = run('gh', 'api', '--paginate', f'repos/{repository}/releases', '--jq',
               '.[] | select(.draft == false and .prerelease == false) | .tag_name',
               capture_output=True, text=True).stdout.splitlines()
    editorial = json.loads((ROOT / 'docs/editorial.json').read_text())
    latest = None
    if tags:
        latest = json.loads(run('gh', 'api', f'repos/{repository}/releases/latest',
                                capture_output=True, text=True).stdout)['tag_name']
    for tag in tags:
        if not re.fullmatch(r'v\d+\.\d+\.\d+(?:[-+][\w.-]+)?', tag):
            raise ValueError(f'Unsupported release tag: {tag}.')
        files = run('git', 'ls-tree', '-r', '--name-only', tag, 'docs/public/kinematic.lua',
                    capture_output=True, text=True).stdout
        if not files.strip():
            print(f'Skipping {tag}: predates versioned documentation assets.')
            continue
        checkout = ROOT / 'docs/.cache/releases' / tag
        run('git', 'worktree', 'add', '--detach', str(checkout), tag)
        # Persist editorial revisions separately from executable versions.
        if tag in editorial:
            revision = editorial[tag]
            if not isinstance(revision, str) or not re.fullmatch(r'[0-9a-f]{40}', revision):
                raise ValueError(f'Editorial revision for {tag} must be a full commit SHA.')
            archive = run('git', 'archive', revision, 'docs', capture_output=True).stdout
            overlay = ROOT / 'docs/.cache/editorial' / tag
            with tarfile.open(fileobj=io.BytesIO(archive)) as source:
                source.extractall(overlay, filter='data')
            shutil.rmtree(checkout / 'docs')
            shutil.copytree(overlay / 'docs', checkout / 'docs')
        for name in ('docs/package.json', 'docs/package-lock.json', 'docs/scripts/docs.py', 'docs/scripts/test_docs.py', 'docs/scripts/docs_release.py'):
            destination = checkout / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        shutil.copyfile(ROOT / 'assets/brand/logo.svg', checkout / 'docs/public/logo.svg')
        for page in (checkout / 'docs/api').glob('*.md'):
            page.write_text(page.read_text().replace('/blob/main/src/', f'/blob/{tag}/src/')
                            .replace('/tree/main/src/', f'/tree/{tag}/src/'))
        (checkout / 'docs/node_modules').symlink_to(ROOT / 'docs/node_modules', target_is_directory=True)
        environment = dict(os.environ, DOCS_VERSION=tag, DOCS_REF=tag)
        run('npm', 'run', 'docs:test', cwd=checkout / 'docs', env=environment)
        variants = [f'versions/{tag}'] + (['stable'] if tag == latest else [])
        for variant in variants:
            environment['DOCS_BASE'] = f'/{repository.split("/")[1]}/{variant}/'
            run('npm', 'run', 'docs:build', cwd=checkout / 'docs', env=environment)
            shutil.copytree(checkout / 'docs/.vitepress/dist', ROOT / 'docs/.cache/pages' / variant)


if __name__ == '__main__':
    build()
