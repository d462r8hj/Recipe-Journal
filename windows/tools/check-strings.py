# Lists texts of the Windows app that have no English translation yet.
# Usage: python windows/tools/check-strings.py  (exit code 1 when something is missing)
import json,re,glob,sys
keys=set()
for f in glob.glob('windows/RecipeJournal/*.cs'):
    for m in re.finditer(r'I18n\.Tf?\("((?:[^"\\]|\\.)*)"', open(f,encoding='utf-8').read()):
        keys.add(m.group(1).replace('\\"','"'))
known=set()
x=json.load(open('apple/Sources/Rezeptbuch/Localizable.xcstrings',encoding='utf-8'))
for k,v in x['strings'].items():
    if 'en' in v.get('localizations',{}): known.add(k)
for f in ['desktop.json','windows.json']:
    known|=set(json.load(open('windows/RecipeJournal/Strings/'+f,encoding='utf-8')).keys())
miss=sorted(k for k in keys if k not in known)
print(len(keys),len(miss))
for k in miss: print(k)
sys.exit(1 if miss else 0)
