"use strict";
// Data-only geometry shared by real pointer handling and focused diagnostics.
(() => {
  const clamp=(n,min,max)=>Math.max(min,Math.min(max,n));
  function move(rect,dx,dy,w,h){return [clamp(rect[0]+dx,-w,2*w-rect[2]),clamp(rect[1]+dy,-h,2*h-rect[3]),rect[2],rect[3]];}
  function resize(rect,dx,dy,w,h,proportional){
    const next=[...rect],maxW=Math.min(2*w,2*w-rect[0]),maxH=Math.min(2*h,2*h-rect[1]);
    if(proportional){
      const change=Math.abs(dx/rect[2])>=Math.abs(dy/rect[3])?dx/rect[2]:dy/rect[3];
      const factor=clamp(1+change,Math.max(1/rect[2],1/rect[3]),Math.min(maxW/rect[2],maxH/rect[3]));
      next[2]=clamp(rect[2]*factor,1,maxW);next[3]=clamp(rect[3]*factor,1,maxH);
    }else{next[2]=clamp(rect[2]+dx,1,maxW);next[3]=clamp(rect[3]+dy,1,maxH);}
    return next;
  }
  function snap(rect,others,w,h,reference,threshold){
    const result=[...rect],guides=[];
    const factors=[reference%3/2,Math.floor(reference/3)/2];
    for(let axis=0;axis<2;axis++){
      const length=axis?h:w,anchor=rect[axis]+rect[axis+2]*factors[axis];
      const targets=[0,length/2,length,...others.flatMap(r=>[r[axis],r[axis]+r[axis+2]/2,r[axis]+r[axis+2]])];
      let best=null,distance=threshold;
      for(const target of targets){const delta=Math.abs(target-anchor),position=target-rect[axis+2]*factors[axis];
        if(position < -length||position+rect[axis+2]>2*length)continue;
        if(delta<=threshold&&(best===null||delta<distance)){best=target;distance=delta;}}
      if(best!==null){result[axis]=best-rect[axis+2]*factors[axis];guides.push({axis,value:best});}
    }
    return {rect:result,guides};
  }
  function viewport(width,height,w,h){
    const scale=Math.max(.01,Math.min((width-48)/w,(height-64)/h));
    return {scale,left:(width+36-w*scale)/2,top:(height-h*scale)/2,width:w*scale,height:h*scale};
  }
  function rulerLabel(axis,fraction,paper){
    return axis==='x'?{x:paper.left+fraction*paper.width,y:paper.top-15,'text-anchor':'middle'}
      :{x:paper.left-15,y:paper.top+fraction*paper.height,'text-anchor':'end','dominant-baseline':'central'};
  }
  // Pick a visibly different hue from the accent, keeping both choices legible
  // on paper. A white outline around snap dashes also separates dark backgrounds.
  function snapColor(rgb){
    const choices=[['#e66100',[230,97,0]],['#1c71d8',[28,113,216]]];
    const distance=target=>target.reduce((sum,n,i)=>sum+(n-rgb[i])**2,0);
    return distance(choices[0][1])>=distance(choices[1][1])?choices[0][0]:choices[1][0];
  }
  globalThis.LecternGeometry={move,resize,snap,viewport,rulerLabel,snapColor};
})();
