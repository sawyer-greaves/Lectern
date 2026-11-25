#!/usr/bin/env python3
"""Opt-in X11 input/capture, restricted to the specified Lectern process window.

Uses existing system libraries; installs nothing. Run only with desktop approval
and GDK_BACKEND=x11 for the app. Never types if another window has input focus.
"""
import ctypes as c
import sys
import time
import struct
import zlib

x = c.CDLL("libX11.so.6")
test = c.CDLL("libXtst.so.6")
Window = c.c_ulong
Display = c.c_void_p
class Attributes(c.Structure):
    _fields_ = [(name, c.c_int) for name in ["x", "y", "width", "height", "border_width", "depth"]] + [
        ("visual", c.c_void_p), ("root", Window), ("kind", c.c_int), ("bit_gravity", c.c_int),
        ("win_gravity", c.c_int), ("backing_store", c.c_int), ("backing_planes", c.c_ulong),
        ("backing_pixel", c.c_ulong), ("save_under", c.c_int), ("colormap", c.c_ulong),
        ("map_installed", c.c_int), ("map_state", c.c_int), ("all_event_masks", c.c_long),
        ("your_event_mask", c.c_long), ("do_not_propagate_mask", c.c_long),
        ("override_redirect", c.c_int), ("screen", c.c_void_p)]
x.XGetWindowAttributes.argtypes = [Display, Window, c.POINTER(Attributes)]
x.XOpenDisplay.argtypes = [c.c_char_p]
x.XOpenDisplay.restype = Display
x.XDefaultRootWindow.argtypes = [Display]
x.XDefaultRootWindow.restype = Window
x.XInternAtom.argtypes = [Display, c.c_char_p, c.c_int]
x.XInternAtom.restype = Window
x.XQueryTree.argtypes = [Display, Window, c.POINTER(Window), c.POINTER(Window), c.POINTER(c.POINTER(Window)), c.POINTER(c.c_uint)]
x.XGetWindowProperty.argtypes = [Display, Window, Window, c.c_long, c.c_long, c.c_int, Window, c.POINTER(Window), c.POINTER(c.c_int), c.POINTER(c.c_ulong), c.POINTER(c.c_ulong), c.POINTER(c.POINTER(c.c_ubyte))]
x.XFree.argtypes = [c.c_void_p]
x.XSetInputFocus.argtypes = [Display, Window, c.c_int, c.c_ulong]
x.XGetInputFocus.argtypes = [Display, c.POINTER(Window), c.POINTER(c.c_int)]
x.XTranslateCoordinates.argtypes = [Display, Window, Window, c.c_int, c.c_int, c.POINTER(c.c_int), c.POINTER(c.c_int), c.POINTER(Window)]
x.XStringToKeysym.argtypes = [c.c_char_p]
x.XStringToKeysym.restype = c.c_ulong
x.XKeysymToKeycode.argtypes = [Display, c.c_ulong]
x.XKeysymToKeycode.restype = c.c_uint
x.XRaiseWindow.argtypes = [Display, Window]
x.XQueryPointer.argtypes = [Display, Window, c.POINTER(Window), c.POINTER(Window), c.POINTER(c.c_int), c.POINTER(c.c_int), c.POINTER(c.c_int), c.POINTER(c.c_int), c.POINTER(c.c_uint)]
x.XSync.argtypes = [Display, c.c_int]
x.XCloseDisplay.argtypes = [Display]
test.XTestFakeKeyEvent.argtypes = [Display, c.c_uint, c.c_int, c.c_ulong]
test.XTestFakeButtonEvent.argtypes = [Display, c.c_uint, c.c_int, c.c_ulong]
test.XTestFakeMotionEvent.argtypes = [Display, c.c_int, c.c_int, c.c_int, c.c_ulong]

display = x.XOpenDisplay(None)
if not display:
    raise SystemExit("X11 display unavailable; this test requires explicit X11 desktop approval")
root = x.XDefaultRootWindow(display)
pid_atom = x.XInternAtom(display, b"_NET_WM_PID", 1)
pid = int(sys.argv[1])
requested_title = sys.argv[7] if len(sys.argv) > 7 else None
name_atom = x.XInternAtom(display, b"_NET_WM_NAME", 1)

def children(window):
    r, parent, result, count = Window(), Window(), c.POINTER(Window)(), c.c_uint()
    if not x.XQueryTree(display, window, c.byref(r), c.byref(parent), c.byref(result), c.byref(count)):
        return []
    values = list(result[:count.value]) if result else []
    if result:
        x.XFree(result)
    return values

def process_id(window):
    actual, fmt, count, remaining, data = Window(), c.c_int(), c.c_ulong(), c.c_ulong(), c.POINTER(c.c_ubyte)()
    status = x.XGetWindowProperty(display, window, pid_atom, 0, 1, 0, 6, c.byref(actual), c.byref(fmt), c.byref(count), c.byref(remaining), c.byref(data))
    result = c.cast(data, c.POINTER(c.c_ulong))[0] if status == 0 and fmt.value == 32 and count.value == 1 and data else None
    if data:
        x.XFree(data)
    return result

def title_matches(window):
    if requested_title is None:
        return True
    actual, fmt, count, remaining, data = Window(), c.c_int(), c.c_ulong(), c.c_ulong(), c.POINTER(c.c_ubyte)()
    status = x.XGetWindowProperty(display, window, name_atom, 0, 1024, 0, 0, c.byref(actual), c.byref(fmt), c.byref(count), c.byref(remaining), c.byref(data))
    value = c.string_at(data, count.value).decode("utf-8", errors="replace") if status == 0 and fmt.value == 8 and data else None
    if data:
        x.XFree(data)
    return value == requested_title

def find(window):
    if process_id(window) == pid and title_matches(window):
        attributes = Attributes()
        if x.XGetWindowAttributes(display, window, c.byref(attributes)) and attributes.map_state == 2 and attributes.width > 100 and attributes.height > 100:
            return window
    for child in children(window):
        match = find(child)
        if match:
            return match
    return None

window = find(root)
if not window:
    raise SystemExit("No X11 window belongs to the specified Lectern PID")

def focused():
    current, revert = Window(), c.c_int()
    x.XGetInputFocus(display, c.byref(current), c.byref(revert))
    candidate = current.value
    while candidate not in (0, 1, root):
        if candidate == window:
            return True
        r, parent, result, count = Window(), Window(), c.POINTER(Window)(), c.c_uint()
        if not x.XQueryTree(display, candidate, c.byref(r), c.byref(parent), c.byref(result), c.byref(count)):
            return False
        if result:
            x.XFree(result)
        candidate = parent.value
    return False

def activate_owned_window():
    # Ask the WM to activate only the PID/title-verified target. Bare XSetInputFocus
    # can be undone when a native transient chooser has just closed.
    class Data(c.Union):
        _fields_ = [("b", c.c_char * 20), ("s", c.c_short * 10), ("l", c.c_long * 5)]
    class Message(c.Structure):
        _fields_ = [("type", c.c_int), ("serial", c.c_ulong), ("send_event", c.c_int),
                    ("display", Display), ("window", Window), ("message_type", Window),
                    ("format", c.c_int), ("data", Data)]
    class Event(c.Union):
        _fields_ = [("message", Message), ("pad", c.c_long * 24)]
    event = Event()
    event.message.type = 33
    event.message.display = display
    event.message.window = window
    event.message.message_type = x.XInternAtom(display, b"_NET_ACTIVE_WINDOW", 0)
    event.message.format = 32
    event.message.data.l[0] = 2
    x.XSendEvent.argtypes = [Display, Window, c.c_int, c.c_long, c.c_void_p]
    x.XSendEvent(display, root, 0, (1 << 19) | (1 << 20), c.byref(event))
    x.XSync(display, 0)
    time.sleep(0.15)

def client_extents():
    atom = x.XInternAtom(display, b"_GTK_FRAME_EXTENTS", 1)
    actual, fmt, count, remaining, data = Window(), c.c_int(), c.c_ulong(), c.c_ulong(), c.POINTER(c.c_ubyte)()
    result = [0, 0, 0, 0]
    if atom:
        status = x.XGetWindowProperty(display, window, atom, 0, 4, 0, 6, c.byref(actual), c.byref(fmt), c.byref(count), c.byref(remaining), c.byref(data))
        if status == 0 and fmt.value == 32 and count.value == 4 and data:
            result = list(c.cast(data, c.POINTER(c.c_ulong))[:4])
        if data:
            x.XFree(data)
    return result

def key(name, down):
    if down and not focused():
        raise SystemExit("Stopped: Lectern lost input focus")
    code = x.XKeysymToKeycode(display, x.XStringToKeysym(name.encode("ascii")))
    if not code:
        raise SystemExit("Unsupported key in test")
    test.XTestFakeKeyEvent(display, code, int(down), 0)
    x.XSync(display, 0)

try:
    action = sys.argv[2]
    if action in ("double-click", "click", "wheel", "hover"):
        px, py, child = c.c_int(), c.c_int(), Window()
        attributes = Attributes()
        if not x.XGetWindowAttributes(display, window, c.byref(attributes)):
            raise SystemExit("Could not inspect Lectern window dimensions")
        left, right, top, bottom = client_extents() if action in ("click", "wheel") else [0, 0, 0, 0]
        scale_x = (attributes.width-left-right) / int(sys.argv[5])
        scale_y = (attributes.height-top-bottom) / int(sys.argv[6])
        x.XTranslateCoordinates(display, window, root, left+round(int(sys.argv[3]) * scale_x), top+round(int(sys.argv[4]) * scale_y), c.byref(px), c.byref(py), c.byref(child))
        if action in ("click", "wheel"):
            activate_owned_window()
        x.XRaiseWindow(display, window)
        x.XSetInputFocus(display, window, 2, 0)
        x.XSync(display, 0)
        if action in ("click", "wheel"):
            # XWayland may transform XTest motion coordinates a second time.
            # Warp to this verified app-local target in root coordinates instead.
            x.XWarpPointer.argtypes = [Display, Window, Window, c.c_int, c.c_int, c.c_uint, c.c_uint, c.c_int, c.c_int]
            x.XWarpPointer(display, 0, root, 0, 0, 0, 0, px.value, py.value)
        else:
            test.XTestFakeMotionEvent(display, -1, px.value, py.value, 0)
        x.XSync(display, 0)
        time.sleep(0.1)
        query_root, query_child = Window(), Window()
        root_x, root_y, local_x, local_y, mask = c.c_int(), c.c_int(), c.c_int(), c.c_int(), c.c_uint()
        x.XQueryPointer(display, window, c.byref(query_root), c.byref(query_child), c.byref(root_x), c.byref(root_y), c.byref(local_x), c.byref(local_y), c.byref(mask))
        if abs(root_x.value - px.value) > 3 or abs(root_y.value - py.value) > 3:
            raise SystemExit(f"Pointer placement differs from X11 coordinates: requested {px.value},{py.value}; actual {root_x.value},{root_y.value}; local {local_x.value},{local_y.value}")
        if not (0 <= local_x.value < attributes.width and 0 <= local_y.value < attributes.height):
            raise SystemExit("Pointer is outside Lectern; no click sent")
        if action == "hover":
            raise SystemExit(0)
        for _ in range(3 if action == "wheel" else 1 if action == "click" else 2):
            x.XQueryPointer(display, window, c.byref(query_root), c.byref(query_child), c.byref(root_x), c.byref(root_y), c.byref(local_x), c.byref(local_y), c.byref(mask))
            if abs(root_x.value - px.value) > 3 or abs(root_y.value - py.value) > 3:
                raise SystemExit("Stopped: pointer moved away from the Lectern test target")
            if not focused():
                current, revert = Window(), c.c_int()
                x.XGetInputFocus(display, c.byref(current), c.byref(revert))
                raise SystemExit(f"Stopped: Lectern lost input focus: target={window}, focus={current.value}, point=({px.value}, {py.value}), local=({local_x.value},{local_y.value}), window={attributes.width}x{attributes.height}")
            test.XTestFakeButtonEvent(display, 5 if action == "wheel" else 1, 1, 0)
            test.XTestFakeButtonEvent(display, 5 if action == "wheel" else 1, 0, 0)
            x.XSync(display, 0)
            time.sleep(0.08)
    elif action == "screenshot":
        # Read only this exact PID/title-matched client window, never the root.
        class XImage(c.Structure):
            _fields_ = [("width", c.c_int), ("height", c.c_int), ("xoffset", c.c_int),
                        ("format", c.c_int), ("data", c.c_void_p), ("byte_order", c.c_int),
                        ("bitmap_unit", c.c_int), ("bitmap_bit_order", c.c_int),
                        ("bitmap_pad", c.c_int), ("depth", c.c_int),
                        ("bytes_per_line", c.c_int), ("bits_per_pixel", c.c_int),
                        ("red_mask", c.c_ulong), ("green_mask", c.c_ulong),
                        ("blue_mask", c.c_ulong)]
        if requested_title is None or window == root:
            raise SystemExit("Screenshot requires an exact Lectern window title")
        attributes = Attributes()
        if not x.XGetWindowAttributes(display, window, c.byref(attributes)) or attributes.map_state != 2:
            raise SystemExit("Lectern window is not viewable")
        width, height = attributes.width, attributes.height
        if not (0 < width <= 8192 and 0 < height <= 8192 and width * height <= 16_000_000):
            raise SystemExit("Lectern capture dimensions exceed the bound")
        x.XRaiseWindow(display, window)
        x.XSync(display, 0)
        time.sleep(0.4)
        if process_id(window) != pid or not title_matches(window):
            raise SystemExit("Lectern capture target changed")
        x.XGetImage.argtypes = [Display, Window, c.c_int, c.c_int, c.c_uint, c.c_uint, c.c_ulong, c.c_int]
        x.XGetImage.restype = c.POINTER(XImage)
        x.XDestroyImage.argtypes = [c.POINTER(XImage)]
        captured = x.XGetImage(display, window, 0, 0, width, height, c.c_ulong(-1), 2)
        if not captured:
            raise SystemExit("Lectern window capture unavailable")
        try:
            img = captured.contents
            if (img.bits_per_pixel, img.byte_order, img.red_mask, img.green_mask, img.blue_mask) != (32, 0, 0xff0000, 0xff00, 0xff):
                raise SystemExit("Unsupported app-window pixel layout")
            if not (width * 4 <= img.bytes_per_line <= width * 4 + 4096):
                raise SystemExit("Unexpected app-window stride")
            pixels = c.string_at(img.data, img.bytes_per_line * height)
        finally:
            x.XDestroyImage(captured)
        rows = bytearray()
        for row in range(height):
            source = pixels[row * img.bytes_per_line:row * img.bytes_per_line + width * 4]
            rgb = bytearray(width * 3)
            rgb[0::3], rgb[1::3], rgb[2::3] = source[2::4], source[1::4], source[0::4]
            rows.append(0)
            rows.extend(rgb)
        def chunk(kind, payload):
            return struct.pack('>I', len(payload)) + kind + payload + struct.pack('>I', zlib.crc32(kind + payload))
        png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(bytes(rows))) + chunk(b'IEND', b'')
        with open(sys.argv[8], 'wb') as output:
            output.write(png)
    elif action == "type":
        key("Control_L", True)
        try:
            key("a", True)
            key("a", False)
        finally:
            key("Control_L", False)
        for char in "typed by keyboard":
            name = "space" if char == " " else char
            key(name, True)
            key(name, False)
            time.sleep(0.02)
    else:
        raise SystemExit("Expected double-click, click, wheel, hover, screenshot or type")
finally:
    x.XCloseDisplay(display)
