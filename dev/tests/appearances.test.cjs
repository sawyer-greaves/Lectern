const {test}=require('node:test');const assert=require('node:assert/strict');
require('../../assets/export/appearances.js');
test('HTML follows native reveal navigation including re-entry, jump and end boundaries',()=>{
 const p=new LecternAppearances([0,2,1]);
 for(const [action,index,step]of [['previous',0,0],['next',1,0],['next',1,1],['next',1,2],['next',2,0],['previous',1,2],['previous',1,1],['previous',1,0],['previous',0,0],['next',1,0],['last',2,0],['next',2,1],['next',2,1],['last',2,0],['first',0,0]]){p.navigate(action);assert.deepEqual([p.index,p.step],[index,step]);}
 p.jump(1);assert.equal(p.step,0);assert.equal(p.previous,true);assert.equal(p.next,true);p.jump(2,1);assert.equal(p.next,false);p.jump(0);assert.equal(p.previous,false);
});
test('slides without appearances retain ordinary bounded navigation',()=>{
 const p=new LecternAppearances([0]);for(const action of ['next','previous','last','first']){p.navigate(action);assert.deepEqual([p.index,p.step],[0,0]);assert.equal(p.next,false);assert.equal(p.previous,false);}
});
