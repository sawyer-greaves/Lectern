"""Generate tiny local media fixtures using existing GStreamer libraries only."""
import ctypes as c
from pathlib import Path
root = Path(__file__).resolve().parents[2] / 'tests' / 'fixtures'
root.mkdir(parents=True, exist_ok=True)
gst=c.CDLL('libgstreamer-1.0.so.0'); obj=c.CDLL('libgobject-2.0.so.0')
gst.gst_init_check.argtypes=[c.c_void_p,c.c_void_p,c.c_void_p]; gst.gst_init_check.restype=c.c_int
assert gst.gst_init_check(None,None,None)
for name,args,result in [('gst_parse_launch',[c.c_char_p,c.c_void_p],c.c_void_p),('gst_element_set_state',[c.c_void_p,c.c_int],c.c_int),('gst_element_get_bus',[c.c_void_p],c.c_void_p),('gst_bus_timed_pop_filtered',[c.c_void_p,c.c_uint64,c.c_uint],c.c_void_p),('gst_message_get_structure',[c.c_void_p],c.c_void_p),('gst_structure_get_name',[c.c_void_p],c.c_char_p),('gst_mini_object_unref',[c.c_void_p],None)]:
    fn=getattr(gst,name);fn.argtypes=args;fn.restype=result
obj.g_object_unref.argtypes=[c.c_void_p]
def make(name,encoder):
    path=root/name
    pipeline=gst.gst_parse_launch(f'videotestsrc num-buffers=30 pattern=ball ! video/x-raw,width=160,height=90,framerate=15/1 ! videoconvert ! {encoder} ! filesink location="{path}"'.encode(),None)
    if not pipeline: raise RuntimeError('Cannot create fixture pipeline')
    bus=gst.gst_element_get_bus(pipeline)
    try:
        if not gst.gst_element_set_state(pipeline,4): raise RuntimeError('Cannot start fixture encoding')
        message=gst.gst_bus_timed_pop_filtered(bus,20_000_000_000,3)
        if not message: raise RuntimeError('Fixture encoding timed out')
        structure=gst.gst_message_get_structure(message)
        failure=structure and gst.gst_structure_get_name(structure)==b'GstMessageError'
        gst.gst_mini_object_unref(message)
        if failure: raise RuntimeError('Fixture encoder unavailable or failed')
    finally:
        gst.gst_element_set_state(pipeline,1);obj.g_object_unref(bus);obj.g_object_unref(pipeline)
    print(name, path.stat().st_size)
make('video.webm','vp8enc deadline=1 ! webmmux')
make('video.mp4','video/x-raw,format=I420 ! openh264enc bitrate=100000 ! h264parse ! mp4mux faststart=true')
# 2×2 red/blue GIF, half-second frames, loop forever. Clear before each literal
# keeps the LZW code width fixed and the fixture reproducible without Pillow.
def frame(color):
    codes=[4,color,4,color,4,color,4,color,5]
    value=sum(code<<(3*i) for i,code in enumerate(codes)); data=value.to_bytes(4,'little')
    return b'\x21\xf9\x04\x00\x32\x00\x00\x00'+b'\x2c\x00\x00\x00\x00\x02\x00\x02\x00\x00\x02'+bytes([len(data)])+data+b'\x00'
gif=b'GIF89a\x02\x00\x02\x00\x80\x00\x00\xff\x00\x00\x00\x00\xff'+b'\x21\xff\x0bNETSCAPE2.0\x03\x01\x00\x00\x00'+frame(0)+frame(1)+b'\x3b'
(root/'video.gif').write_bytes(gif);print('video.gif',len(gif))
