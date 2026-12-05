#!/usr/bin/env python3
"""Validate generated-only PPTX fixtures with Python's standard ZIP/XML readers.
Usage: python3 dev/test-pptx.py .cache/v18-check/fixture.pptx [demo.pptx]
No Office process, network, package installation or user project is needed.
"""
import io, posixpath, sys, zipfile, xml.etree.ElementTree as ET
P='http://schemas.openxmlformats.org/presentationml/2006/main'
R='http://schemas.openxmlformats.org/officeDocument/2006/relationships'
CT='http://schemas.openxmlformats.org/package/2006/content-types'

def check(path):
 with zipfile.ZipFile(path) as z:
  assert z.testzip() is None
  names=set(z.namelist());assert len(names)==len(z.namelist())
  assert not any(n.startswith('/') or '..' in n.split('/') for n in names)
  xml={n:ET.fromstring(z.read(n)) for n in names if n.endswith(('.xml','.rels'))}
  types=xml['[Content_Types].xml']; defaults={e.get('Extension') for e in types if e.tag.endswith('Default')};overrides={e.get('PartName') for e in types if e.tag.endswith('Override')}
  for n in names:
   assert '/'+n in overrides or n.rsplit('.',1)[-1] in defaults or n=='[Content_Types].xml',n
  for n,root in xml.items():
   if not n.endswith('.rels'):continue
   base=posixpath.dirname(posixpath.dirname(n)) if n!='_rels/.rels' else ''
   ids=set()
   for rel in root:
    assert rel.get('Id') not in ids;ids.add(rel.get('Id'))
    assert rel.get('TargetMode')!='External'
    target=posixpath.normpath(posixpath.join(base,rel.get('Target')));assert target in names,(n,target)
   if n!='_rels/.rels':
    owner=posixpath.join(base,posixpath.basename(n)[:-5])
    for e in xml[owner].iter():
     for attr,val in e.attrib.items():
      if attr.startswith('{'+R+'}') and val:assert val in ids,(owner,val)
  count=0;steps=0
  for n,root in xml.items():
   if not n.startswith('ppt/slides/slide') or not n.endswith('.xml'):continue
   count+=1;shape_ids={e.get('id') for e in root.iter('{'+P+'}cNvPr')};timing=list(root.iter('{'+P+'}cTn'));ids=[e.get('id') for e in timing];assert len(ids)==len(set(ids))
   for e in root.iter('{'+P+'}spTgt'):assert e.get('spid') in shape_ids
   for e in root.iter('{'+P+'}tn'):assert e.get('val') in ids
   effects=[e for e in timing if e.get('nodeType')=='clickEffect'];steps+=len(effects)
   for e in effects:assert e.get('presetClass')=='entr' and e.get('presetID')=='1'
   assert not list(root.iter('{'+P+'}transition'))
   for e in root.iter():assert e.tag not in ['{'+P+'}animMotion','{'+P+'}animEffect']
  for n in names:
   b=z.read(n);assert b'PPTX_PRIVATE_NOTES_SENTINEL' not in b
   assert not n.endswith(('.html','.bib'))
  assert count==len(list(xml['ppt/presentation.xml'].iter('{'+P+'}sldId')))
  print(f'{path}: CRC, XML, content types, internal relationships, {count} slides / {steps} instant grouped steps, privacy passed')
  if path.endswith('fixture.pptx'):
   from pathlib import Path
   for ext in ['mp4','webm','gif']:
    actual=[z.read(n) for n in names if n.startswith('ppt/media/video') and n.endswith('.'+ext)];assert actual==[Path('tests/fixtures/video.'+ext).read_bytes()]
   assert count==2 and steps==3
   print('Original MP4/WebM/GIF bytes all match source fixtures')

if __name__=='__main__':
 for path in sys.argv[1:]:check(path)
