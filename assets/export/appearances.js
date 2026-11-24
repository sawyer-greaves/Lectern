"use strict";
// Transient playback only. The Rust presenter uses the same bounded rules.
(() => {
  class Appearances {
    constructor(steps,index=0){this.steps=steps;this.jump(index);}
    jump(index,step=0){this.index=Math.max(0,Math.min(this.steps.length-1,index));this.step=Math.max(0,Math.min(this.steps[this.index],step));}
    get previous(){return this.index>0||this.step>0;}
    get next(){return this.index+1<this.steps.length||this.step<this.steps[this.index];}
    navigate(action){
      if(action==='next'){if(this.step<this.steps[this.index])this.step++;else if(this.index+1<this.steps.length)this.jump(this.index+1);}
      else if(action==='previous'){if(this.step>0)this.step--;else if(this.index>0)this.jump(this.index-1,this.steps[this.index-1]);}
      else if(action==='first')this.jump(0);
      else if(action==='last')this.jump(this.steps.length-1);
    }
  }
  globalThis.LecternAppearances=Appearances;
})();
