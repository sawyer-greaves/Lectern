"use strict";
// Only the iframe may run imported code. It has no same-origin privilege.
window.LecternInteractive = Object.freeze({open(base64,mount,onClose){
  const parts=[];for(let i=0;i<base64.length;i+=65536){const s=atob(base64.slice(i,i+65536));parts.push(Uint8Array.from(s,c=>c.charCodeAt(0)));}
  const url=URL.createObjectURL(new Blob(parts,{type:'text/html;charset=utf-8'}));
  const frame=document.createElement('iframe');frame.title='Interactive HTML figure';
  frame.setAttribute('sandbox','allow-scripts');
  frame.setAttribute('allow',"accelerometer 'none'; autoplay 'none'; camera 'none'; clipboard-read 'none'; clipboard-write 'none'; display-capture 'none'; geolocation 'none'; gyroscope 'none'; microphone 'none'; payment 'none'; usb 'none'; fullscreen 'none'");
  frame.referrerPolicy='no-referrer';frame.className='interactive-frame';
  const message=e=>{if(e.source===frame.contentWindow && e.data==='lectern-interactive-close')onClose();};
  addEventListener('message',message);frame.src=url;mount.append(frame);
  return {frame,dispose(){removeEventListener('message',message);frame.removeAttribute('src');frame.remove();URL.revokeObjectURL(url);}};
}});
