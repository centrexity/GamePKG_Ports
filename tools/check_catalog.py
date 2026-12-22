"""Check the published catalog recipe metadata without downloading any game."""
from pathlib import Path
from port_sources import recipe_path, repositories
import hashlib,json,tomllib,re
from urllib.parse import urlsplit
ROOT=Path(__file__).resolve().parents[1]
identity=json.loads((ROOT/'creator-identity.json').read_text());public=bytes.fromhex(identity['creator_public_key'])
assert len(public)==32 and hashlib.sha256(public).hexdigest()==identity['creator_fingerprint']
halo=recipe_path('halo')
assert (halo/'manifest.toml').is_file() and not (halo/'manifest.draft.toml').exists()
pin=json.loads((ROOT/'tools'/'opence-pin.json').read_text())
assert pin['vendored'] is False and pin['license']=='AGPL-3.0-or-later'
assert pin['commit']=='ce95f7deed5bbf726e50a9d5fe5227437194cf3b' and pin['profile']=='opence-ce95f7de'
manifest=(halo/'manifest.toml').read_text()
assert 'builtin_engine = "opence-ce95f7de"' in manifest and 'id = "com.gamepkg.halo"' in manifest
assert pin['commit'][:8] in manifest and 'network = false' in manifest
import os
forbidden=[]
for dirpath, dirnames, filenames in os.walk(halo):
    dirnames[:]=[name for name in dirnames if name!='.git']
    for name in dirnames+filenames:
        lowered=name.casefold()
        if lowered in {'maps','custom_maps'} or lowered.endswith(('.iso','.xiso','.map','.wad','.sfc','.smc','.rom')):
            forbidden.append(name)
assert not forbidden,forbidden
print('OpenCE recipe is unvendored and contains no game data.')
catalog=tomllib.loads((ROOT/'ports.gamepkglist').read_text());assert catalog['format_version']==1
recipes={}
for row in repositories():
    status = row.get('catalog_status', 'recipe')
    assert status in {'recipe', 'scaffold'}, f"unknown catalog status: {status}"
    if status == 'scaffold':
        # A development-only repository must be initialized, but must not
        # advertise an incomplete or unsigned downloadable package.
        relative = Path(row['checkout_directory']) / row['recipe_subdirectory']
        assert not relative.is_absolute() and '..' not in relative.parts
        scaffold = ROOT / relative
        assert (scaffold / 'README.md').is_file(), f"uninitialized scaffold: {scaffold}"
        assert not (scaffold / 'manifest.toml').exists(), f"review scaffold before admitting its recipe: {scaffold}"
        continue
    manifest_path=recipe_path(row['package_directory'])/'manifest.toml'
    recipe=tomllib.loads(manifest_path.read_text())
    assert recipe['id']==row['id']
    recipes[recipe['id']]=row['package_directory']
registered_manifests={recipe_path(name)/'manifest.toml' for name in recipes.values()}
assert not (set(ROOT.glob('*/manifest.toml'))-registered_manifests), 'unregistered top-level recipe'
catalog_ids=[game['id'] for game in catalog['games']]
assert len(catalog_ids)==len(set(catalog_ids))
assert set(catalog_ids)==set(recipes), (set(catalog_ids)^set(recipes))
halo_entry=next(g for g in catalog['games'] if g['id']=='com.gamepkg.halo')
assert halo_entry['version']=='0.1.0' and halo_entry['requires_rom'] is False
assert 'i686' in halo_entry['description'] and 'No Halo assets' in halo_entry['description'] and 'no OpenCE source' in halo_entry['description']
assert halo_entry['download_url'].endswith('/v0.1.6/halo.gamepkg')
for game in catalog['games']:
 name=recipes[game['id']];source=recipe_path(name);m=tomllib.loads((source/'manifest.toml').read_text())
 assert game['version']==m['version'] and game['id']==m['id']
 # Catalog previews may explain host/data requirements beyond signed descriptions.
 assert m.get('description')
 assert isinstance(game.get('description'),str) and 0<len(game['description'])<=2048 and not any(ord(c)<32 for c in game['description'])
 assert m.get('title') and m.get('author') and m.get('homepage') and m.get('genres')
 assert game['requires_rom']==bool(m.get('requires_rom') or m.get('roms'))
 # A release can add a package without changing its game version, and retain
 # immutable URLs for older unchanged packages.
 url=urlsplit(game['download_url'])
 assert url.scheme=='https' and url.netloc=='github.com' and not url.query and not url.fragment
 download=re.fullmatch(r'/centrexity/GamePKG_Ports/releases/download/v[0-9]+\.[0-9]+\.[0-9]+/([A-Za-z0-9._-]+)\.gamepkg',url.path)
 assert download,url.path
 package=download.group(1)
 assert m['update_url']==f'https://github.com/centrexity/GamePKG_Ports/releases/latest/download/{package}.gamepkg'
 assert hashlib.sha256((source/'source/Cargo.lock').read_bytes()).hexdigest()==m['lockfile_sha256']
 assert not tomllib.loads((source/'source/Cargo.toml').read_text()).get('dependencies')
print(f"All {len(catalog['games'])} catalog entries match their dependency-free recipes and release/update URLs.")

# Artwork provenance and signed attribution travel with each thumbnail update.
# Provenance is per-recipe metadata; every catalog thumbnail is still checked
# for a bounded PNG below, and any recorded provenance must match its file.
import struct
provenance=json.loads((ROOT/'artwork/thumbnails/provenance.json').read_text())
assert len({item['game'] for item in provenance})==len(provenance)
assert {item['game'] for item in provenance} <= set(recipes.values())
for item in provenance:
 data=(recipe_path(item['game'])/'thumbnail.png').read_bytes()
 assert data[:8]==b'\x89PNG\r\n\x1a\n'
 width,height=struct.unpack('>II',data[16:24]);assert 1<=width<=512 and 1<=height<=512
 assert hashlib.sha256(data).hexdigest()==item['thumbnail_sha256']
 notice=(recipe_path(item['game'])/'NOTICE').read_text()
 assert item['author'] in notice and item['license'].split('-')[0] in notice
for game in catalog['games']:
 data=(recipe_path(recipes[game['id']])/'thumbnail.png').read_bytes()
 assert data[:8]==b'\x89PNG\r\n\x1a\n'
 width,height=struct.unpack('>II',data[16:24]);assert 1<=width<=512 and 1<=height<=512
print(f'All {len(catalog["games"])} catalog thumbnails have bounded PNG dimensions; {len(provenance)} carry recorded provenance and notices.')
