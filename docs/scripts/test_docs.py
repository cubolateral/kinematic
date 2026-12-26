import html
import importlib.util
import re
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('docs', Path(__file__).with_name('docs.py'))
docs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(docs)


class DocumentationTests(unittest.TestCase):
    def test_guide_projects_preserve_manual_edits_and_scene_order(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory() as temporary:
            root = Path(temporary)
            project = root / 'guide/projects/start'
            (project / 'scenes').mkdir(parents=True)
            (project / 'kinematic').mkdir()
            first = project / 'scenes/01-first.lua'
            second = project / 'scenes/02-second.lua'
            first.write_text('return function(s) end\n')
            second.write_text('return function(s) s:wait(1) end\n')
            manifest = project / 'kinematic/project.ron'
            manifest.write_text('(scenes: ["scenes/01-first.lua", "scenes/02-second.lua"])')
            page = root / 'guide/start.md'
            blocks = [f'<GuideDemo name="{name}"{attributes}>\n<!-- demo: {name} -->\n'
                      f'<<< ./projects/start/scenes/{scene.name}\n</GuideDemo>'
                      for name, attributes, scene in [('first', ' still', first), ('second', '', second)]]
            page.write_text('\n'.join(blocks))
            (root / 'guide/help.md').write_text('```md\n' + blocks[0] + '\n```\n')
            second.write_text('return function(s) s:wait(2) end\n')
            before = {path: path.read_bytes() for path in (first, second, manifest)}

            with patch.object(docs, 'DOCS', root), patch.object(docs, 'run') as run:
                self.assertEqual(docs.guide_projects(), [project])
                self.assertEqual(docs.guide_demos(), [
                    ('guide-first', project, first, True),
                    ('guide-second', project, second, False),
                ])
                docs.examples(guide_only=True)
                run.assert_called_once_with(docs.binary(), '--check', str(project))
                self.assertEqual(before, {path: path.read_bytes() for path in before})

                page.write_text('\n'.join(blocks).replace('name="first"', 'name="different"'))
                with self.assertRaisesRegex(AssertionError, 'preview and source'):
                    docs.guide_demos()
                page.write_text('\n'.join(blocks).replace('01-first.lua', 'missing.lua'))
                with self.assertRaisesRegex(AssertionError, 'missing scene'):
                    docs.guide_demos()

    def test_media_selects_each_scene_only_in_a_temporary_project_copy(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory() as temporary:
            root = Path(temporary)
            project = root / 'guide/projects/start'
            (project / 'kinematic').mkdir(parents=True)
            (project / 'scenes').mkdir()
            (project / 'assets').mkdir()
            (project / 'assets/photo.jpg').write_bytes(b'Image bytes.')
            first = project / 'scenes/01-first.lua'
            second = project / 'scenes/02-second.lua'
            first.write_text('return function(s) end\n')
            second.write_text('return function(s) s:wait(2) end\n')
            manifest = project / 'kinematic/project.ron'
            original = '(scenes: ["scenes/01-first.lua", "scenes/02-second.lua"])'
            manifest.write_text(original)
            rendered = []

            def fake_run(*args):
                if args[1] == '--render':
                    copied = Path(args[2])
                    rendered.append((copied / 'kinematic/project.ron').read_text())
                    self.assertEqual((copied / 'assets/photo.jpg').read_bytes(), b'Image bytes.')
                    (copied / 'output').mkdir()
                    (copied / 'output/video.mp4').write_bytes(b'Video bytes.')
                else:
                    self.assertEqual(args[0], 'ffmpeg')
                    Path(args[-1]).write_bytes(b'Poster bytes.')

            sources = [('guide-first', project, first, True), ('guide-second', project, second, False)]
            with patch.object(docs, 'DOCS', root), patch.object(docs, 'media_sources', return_value=sources), \
                    patch.object(docs, 'run', side_effect=fake_run), patch.object(docs, 'verify_media'):
                docs.media(guide_only=True)

            self.assertEqual(rendered, ['(scenes: ["scenes/01-first.lua"])',
                                        '(scenes: ["scenes/02-second.lua"])'])
            self.assertEqual(manifest.read_text(), original)
            self.assertFalse((root / 'public/previews/guide-first.mp4').exists())
            self.assertTrue((root / 'public/previews/guide-first.png').is_file())
            self.assertTrue((root / 'public/previews/guide-second.mp4').is_file())

    def test_api_signatures_preserve_types_and_descriptions_in_compact_highlighted_entries(self):
        def visible(markup):
            return html.unescape(re.sub(r'<[^>]+>', '', markup))

        block = '''--- Independent canvas.
---@class Kinematic.Canvas2D: Kinematic.Object
---@field signal fun(self: Kinematic.Canvas2D, callback: fun(object: Kinematic.Canvas2D, frame: {time:number, dt:number})): Kinematic.Signal Runs after evaluation.
---@field filter? Kinematic.Track<'nearest' | 'linear'> Sampling mode. Default: "nearest".
---@field zoom number Magnification. Default: 1.5. Minimum: 0.001.
---@field position Kinematic.Vec2 Initial position. Default: [0, 1].'''
        rendered = '\n'.join(docs.render_api_block(
            block, type_names={'Object', 'Track', 'Signal', 'Vec2'}))
        plain = visible(rendered)
        self.assertIn('frame: {time: number, dt: number})): Signal', plain)
        self.assertIn('Runs after evaluation.', plain)
        self.assertIn('filter?: Track<\'nearest\' | \'linear\'> = "nearest"', plain)
        self.assertIn('zoom: number = 1.5', plain)
        self.assertIn('Magnification. Minimum: 0.001.', plain)
        self.assertIn('position: Vec2 = {0, 1}', plain)
        self.assertIn('Sampling mode.', plain)
        self.assertNotIn('Default:', plain)
        self.assertIn('href="Object.html"', rendered)
        self.assertIn('href="Signal.html"', rendered)
        self.assertIn('class="api-string"', rendered)
        self.assertIn('class="api-literal"', rendered)
        self.assertIn('{#property-filter}', rendered)
        self.assertNotIn('---@', rendered)
        self.assertNotIn('<dl', rendered)

        method = '''--- Schedules an animation.
---@generic T
---@param self Kinematic.Track<T>
---@param easing? "soft_light" | "linear" Interpolation curve.
---@return Kinematic.Animation Prepared animation.
function Track:play(easing) end'''
        rendered = '\n'.join(docs.render_api_block(method, type_names={'Animation'}))
        plain = visible(rendered)
        self.assertIn('Track:play(easing?: "soft_light" | "linear"): Animation', plain)
        self.assertIn('Interpolation curve.', plain)
        self.assertIn('Prepared animation.', plain)
        self.assertIn('{#track-play-easing}', rendered)
        self.assertIn('href="Animation.html"', rendered)
        self.assertIn('class="api-function"', rendered)
        self.assertIn('class="api-parameter"', rendered)
        self.assertNotIn('self', plain)
        self.assertNotIn('### Parameters', plain)
        self.assertNotIn('### Returns', plain)
        self.assertNotIn('function Track', plain)

    def test_documented_defaults_preserve_unstructured_prose_and_lua_values(self):
        self.assertEqual(docs.property_default('Pose. Default: [0.0, 1.0, 0.5].'),
                         ('{0, 1, 0.5}', 'Pose.'))
        self.assertEqual(docs.property_default('Visible. Default: false.'), ('false', 'Visible.'))
        self.assertEqual(docs.property_default('Empty. Default: null.'), ('nil', 'Empty.'))
        for description in ('Default: nearest.', 'Default: [] (1.00).', 'Uses the default font.'):
            self.assertEqual(docs.property_default(description), ('', description))

    def test_registered_functions_are_preserved_once_with_their_annotations(self):
        source = (docs.DOCS / 'public/kinematic.lua').read_text()
        pages = docs.api_pages(source)
        generated = '\n'.join('\n'.join(blocks) for blocks in pages.values())
        for line in source.splitlines():
            if line.startswith('function ') or line.startswith('---@field '):
                self.assertIn(line, generated)
            if line.startswith('function '):
                self.assertEqual(generated.count(line + '\n'), source.count(line + '\n'))
        self.assertTrue(all(any(block.strip() for block in blocks) for blocks in pages.values()))
        self.assertIn('---@field source Kinematic.AudioResource', '\n'.join(pages['AudioOptions']))
        self.assertIn('---@alias Kinematic.Easing "linear"|', '\n'.join(pages['Aliases']))
        self.assertNotIn('Easing', pages)
        self.assertIn('Default: 128. Minimum: 0.', generated)
        self.assertIn('function Text2D:morph(text, group)', '\n'.join(pages['Text2D']))
        self.assertNotIn('function Text2D:morph', '\n'.join(pages['Circle']))
        self.assertIn('function Track:to(value)', '\n'.join(pages['Track']))

    def test_missing_anchor_is_rejected_after_html_rendering(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        with TemporaryDirectory() as temporary:
            root = Path(temporary)
            output = root / '.vitepress/dist'
            output.mkdir(parents=True)
            page = output / 'index.html'
            page.write_text('<h1 id="revisao">Revisão</h1><a href="#revisão">Link</a>')
            with patch.object(docs, 'DOCS', root), patch.object(docs, 'projects', return_value=[]):
                with self.assertRaisesRegex(AssertionError, 'missing anchor'):
                    docs.links()
                page.write_text('<h1 id="revisao">Revisão</h1><a href="#revisao">Link</a>')
                docs.links()

    def test_release_uses_current_logo_and_requested_editorial_content(self):
        from tempfile import TemporaryDirectory
        from unittest.mock import patch
        import json
        import docs_release
        for editorial_tag, expected in [('', 'Tagged guide.'), ('v0.1.0', 'Corrected guide.')]:
            with self.subTest(editorial_tag=editorial_tag), TemporaryDirectory() as temporary:
                root = Path(temporary)
                for name, content in {
                    'assets/brand/logo.svg': '<svg id="current"/>',
                    'docs/index.md': 'Corrected guide.',
                    'docs/api/Scene.md': 'https://github.com/owner/repo/blob/main/src/api.lua',
                    'docs/public/kinematic.lua': 'Tagged Lua definitions.',
                    'docs/public/logo.svg': '<svg id="previous"/>',
                    'docs/editorial.json': json.dumps({editorial_tag: 'a' * 40} if editorial_tag else {}),
                    'docs/package.json': '{}', 'docs/package-lock.json': '{}',
                    'docs/scripts/docs.py': '', 'docs/scripts/test_docs.py': '', 'docs/scripts/docs_release.py': '',
                }.items():
                    path = root / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_text(content)
                (root / 'docs/node_modules').mkdir()
                def execute(*args, cwd=root, **kwargs):
                    self.assertNotIn(args[0], ('cargo', 'pwsh', 'xvfb-run'))
                    self.assertNotIn(args, [('npm', 'run', 'docs:examples'), ('npm', 'run', 'docs:media')])
                    result = ''
                    if args[:3] == ('gh', 'api', '--paginate'):
                        result = 'v0.0.1\nv0.1.0\n'
                    elif args[:2] == ('gh', 'api'):
                        result = json.dumps({'tag_name': 'v0.1.0'})
                    elif args[:2] == ('git', 'archive'):
                        import io, tarfile
                        buffer = io.BytesIO()
                        with tarfile.open(fileobj=buffer, mode='w') as archive:
                            archive.add(root / 'docs/index.md', arcname='docs/index.md')
                            archive.add(root / 'docs/editorial.json', arcname='docs/editorial.json')
                            archive.add(root / 'docs/api', arcname='docs/api')
                            archive.add(root / 'docs/public', arcname='docs/public')
                        result = buffer.getvalue()
                    elif args[:2] == ('git', 'ls-tree'):
                        result = '' if args[4] == 'v0.0.1' else 'docs/public/kinematic.lua'
                    elif args[:3] == ('git', 'worktree', 'add'):
                        checkout = Path(args[-2])
                        (checkout / 'docs').mkdir(parents=True)
                        (checkout / 'docs/index.md').write_text('Tagged guide.')
                        docs.shutil.copytree(root / 'docs/api', checkout / 'docs/api')
                        docs.shutil.copytree(root / 'docs/public', checkout / 'docs/public')
                        (checkout / 'src').mkdir()
                        (checkout / 'src/api.lua').write_text('Tagged runtime.')
                    elif args == ('npm', 'run', 'docs:build'):
                        output = cwd / '.vitepress/dist'
                        output.mkdir(parents=True, exist_ok=True)
                        (output / 'index.html').write_text((cwd / 'index.md').read_text())
                        docs.shutil.copyfile(cwd / 'public/logo.svg', output / 'logo.svg')
                    return docs.subprocess.CompletedProcess(args, 0, result)
                with patch.object(docs_release, 'ROOT', root), patch.object(docs_release, 'run', execute), patch.dict(docs.os.environ, {'GH_REPO': 'owner/kinematic'}):
                    docs_release.build()
                self.assertFalse((root / 'docs/.cache/releases/v0.0.1').exists())
                self.assertIn('/blob/v0.1.0/src/', (root / 'docs/.cache/releases/v0.1.0/docs/api/Scene.md').read_text())
                self.assertEqual((root / 'docs/.cache/releases/v0.1.0/docs/public/kinematic.lua').read_text(), 'Tagged Lua definitions.')
                self.assertEqual((root / 'docs/.cache/pages/stable/index.html').read_text(), expected)
                self.assertEqual((root / 'docs/.cache/pages/versions/v0.1.0/index.html').read_text(), expected)
                self.assertEqual((root / 'docs/.cache/pages/stable/logo.svg').read_text(), '<svg id="current"/>')
                self.assertEqual((root / 'docs/.cache/pages/versions/v0.1.0/logo.svg').read_text(), '<svg id="current"/>')
                self.assertEqual((root / 'docs/.cache/releases/v0.1.0/src/api.lua').read_text(), 'Tagged runtime.')

    def test_version_entry_points_use_the_generated_theme_and_available_version(self):
        from tempfile import TemporaryDirectory
        with TemporaryDirectory() as temporary:
            root = Path(temporary)
            assets = root / 'dev/assets'
            assets.mkdir(parents=True)
            (assets / 'style.test.css').write_text('body { background: black; }')
            docs.run('python3', str(docs.ROOT / 'docs/scripts/docs_landing.py'), str(root))
            self.assertIn('url=./dev/', (root / 'index.html').read_text())
            self.assertIn('../dev/assets/style.test.css', (root / 'versions/index.html').read_text())
            (root / 'stable').mkdir()
            (root / 'stable/index.html').write_text('Stable version.')
            (root / 'versions/v0.1.0').mkdir()
            docs.run('python3', str(docs.ROOT / 'docs/scripts/docs_landing.py'), str(root))
            self.assertIn('url=./stable/', (root / 'index.html').read_text())
            self.assertIn('./v0.1.0/', (root / 'versions/index.html').read_text())
