"""Check the published catalog recipe metadata without downloading any game."""
from pathlib import Path
import hashlib,json,tomllib,re
from urllib.parse import urlsplit
ROOT=Path(__file__).resolve().parents[1]
identity=json.loads((ROOT/'creator-identity.json').read_text());public=bytes.fromhex(identity['creator_public_key'])
assert len(public)==32 and hashlib.sha256(public).hexdigest()==identity['creator_fingerprint']
halo=ROOT/'halo'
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
for manifest_path in ROOT.glob('*/manifest.toml'):
    recipe=tomllib.loads(manifest_path.read_text())
    recipes[recipe['id']]=manifest_path.parent.name
catalog_ids=[game['id'] for game in catalog['games']]
assert len(catalog_ids)==len(set(catalog_ids))
assert set(catalog_ids)<=set(recipes), (set(catalog_ids)-set(recipes))
# Recipes that have not yet moved to GamePKG native services stay in the
# repository but are deliberately absent from the stable release catalog.
preview=set(recipes)-set(catalog_ids)
for game_id in preview:
 m=tomllib.loads((ROOT/recipes[game_id]/'manifest.toml').read_text())
 # A preview may be unmigrated, or migrated but still on the retired native
 # game_tick entry. Only game_main packages belong in the release catalog.
 assert not m.get('native_services') or m.get('native_service_entry')=='game_tick', f'{game_id} is migrated and must be in the release catalog'
assert 'com.gamepkg.halo' in preview, 'Halo must wait for native-services migration'
halo_recipe=tomllib.loads((halo/'manifest.toml').read_text())
assert halo_recipe['version']=='0.1.0' and not halo_recipe.get('requires_rom')
assert '32-bit' in halo_recipe['description'] and 'No Halo assets' in halo_recipe['description'] and 'no OpenCE source' in halo_recipe['description']
for game in catalog['games']:
 name=recipes[game['id']];source=ROOT/name;m=tomllib.loads((source/'manifest.toml').read_text())
 assert game['version']==m['version'] and game['id']==m['id']
 assert m.get('native_services') is True and not m.get('builtin_engine'), f'{game["id"]} is not on native services'
 assert m.get('native_service_entry','game_main')!='game_tick', f'{game["id"]} still uses the retired native game_tick entry'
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
 data=(ROOT/item['game']/'thumbnail.png').read_bytes()
 assert data[:8]==b'\x89PNG\r\n\x1a\n'
 width,height=struct.unpack('>II',data[16:24]);assert 1<=width<=512 and 1<=height<=512
 assert hashlib.sha256(data).hexdigest()==item['thumbnail_sha256']
 notice=(ROOT/item['game']/'NOTICE').read_text()
 assert item['author'] in notice and item['license'].split('-')[0] in notice
for game in catalog['games']:
 data=(ROOT/recipes[game['id']]/'thumbnail.png').read_bytes()
 assert data[:8]==b'\x89PNG\r\n\x1a\n'
 width,height=struct.unpack('>II',data[16:24]);assert 1<=width<=512 and 1<=height<=512
print(f'All {len(catalog["games"])} catalog thumbnails have bounded PNG dimensions; {len(provenance)} carry recorded provenance and notices.')
