#!/usr/bin/env python3
"""Build offline compatibility files from already-approved, cached JS inputs.
Never downloads, installs or executes a library. Re-run from the repository root.
"""
import hashlib
import json
from pathlib import Path

manifest = json.loads(Path('dev/fixtures/interactive-libraries.json').read_text())
libraries = {}
for item in manifest['libraries']:
    data = (Path(manifest['destination']) / (item['name'] + '.js')).read_bytes()
    if len(data) > item['maximum_bytes'] or hashlib.sha256(data).hexdigest() != item['sha256']:
        raise SystemExit('Cached input differs from approved manifest: ' + item['name'])
    libraries[item['name']] = data.decode('utf-8')
root = Path('.cache/interactive-fixtures')
root.mkdir(parents=True, exist_ok=True)

def script(text):
    return '<script>' + text.replace('</script', '<\\/script') + '</script>'

def page(body, names, code):
    return '<!doctype html><meta charset="utf-8"><style>body{margin:0;background:white}#plot{width:800px;height:450px}</style><div id="plot"></div>' + ''.join(script(libraries[n]) for n in names) + script(code)

plotly = '''
window.ready=Plotly.newPlot('plot',[{x:[0,1,2,3,4],y:[0,1,4,2,5],mode:'lines+markers',name:'Signal'}],{width:800,height:450,title:{text:'Plotly offline fixture'}},{responsive:true,displaylogo:false});
addEventListener('message',async e=>{if(e.source!==parent||e.data!=='compat-test')return;try{await ready;await Plotly.relayout('plot',{'xaxis.range':[1,3]});Plotly.Fx.hover('plot',[{curveNumber:0,pointNumber:2}]);await new Promise(r=>setTimeout(r,80));const p=document.querySelector('#plot');parent.postMessage({compat:'plotly',ok:p._fullLayout.xaxis.range[0]===1&&!!document.querySelector('.hovertext')&&!!document.querySelector('.modebar')},'*');}catch(error){parent.postMessage({compat:'plotly',ok:false,error:String(error)},'*');}});
'''
(root/'plotly.html').write_text(page('', ['plotly'], plotly))
spec = {'width':800,'height':450,'axes':[{'xlim':[0,4],'ylim':[0,6],'bbox':[.1,.15,.85,.75],'lines':[{'data':'points','color':'#3f796b','linewidth':2}],'markers':[{'data':'points','id':'sample-points','facecolor':'#3f796b','edgecolor':'white','markersize':9}]}], 'data':{'points':[[0,0],[1,1],[2,4],[3,2],[4,5]]},'plugins':[{'type':'reset'},{'type':'zoom','button':True,'enabled':True},{'type':'boxzoom','button':True,'enabled':False},{'type':'tooltip','id':'sample-points','labels':['A','B','C','D','E']}]}
mpl = 'mpld3.draw_figure("plot",'+json.dumps(spec)+''');
addEventListener('message',async e=>{if(e.source!==parent||e.data!=='compat-test')return;try{const f=mpld3.figures[0],a=f.axes[0];a.doZoom(false,d3.zoomIdentity.translate(20,10).scale(1.5),0);await new Promise(r=>setTimeout(r,80));parent.postMessage({compat:'mpld3',ok:!!document.querySelector('svg.mpld3-figure')&&!!document.querySelector('.mpld3-toolbar')&&a.lastTransform.k===1.5},'*');}catch(error){parent.postMessage({compat:'mpld3',ok:false,error:String(error)},'*');}});
'''
(root/'mpld3.html').write_text(page('', ['d3','mpld3'], mpl))
print('Prepared', root/'plotly.html', 'and', root/'mpld3.html', '(no library execution)')
