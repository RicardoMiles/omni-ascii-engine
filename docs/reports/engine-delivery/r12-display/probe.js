ObjC.import('CoreGraphics'); ObjC.import('ApplicationServices'); ObjC.import('AppKit');
function run(argv) {
  var pid = parseInt(argv[0]);
  var out = {};
  var a = $.NSRunningApplication.runningApplicationWithProcessIdentifier(pid);
  out.app = {bundle_id: a.bundleIdentifier.js, name: a.localizedName.js, active: a.active, activation_policy_regular: a.activationPolicy == 0, finished_launching: a.finishedLaunching};
  var list = ObjC.deepUnwrap(ObjC.castRefToObject($.CGWindowListCopyWindowInfo($.kCGWindowListOptionOnScreenOnly, 0)));
  out.cg_windows = list.filter(function (w) { return w.kCGWindowOwnerPID == pid; }).map(function (w) {
    return {owner: w.kCGWindowOwnerName, title: w.kCGWindowName === undefined ? null : w.kCGWindowName, layer: w.kCGWindowLayer, bounds: w.kCGWindowBounds, onscreen: w.kCGWindowIsOnscreen};
  });
  out.ax_trusted = $.AXIsProcessTrusted();
  var ax = $.AXUIElementCreateApplication(pid);
  var t0 = Date.now();
  var ref = Ref();
  var err = $.AXUIElementCopyAttributeValue(ax, $('AXWindows'), ref);
  out.ax_windows_err = err; out.ax_ms = Date.now() - t0;
  if (err == 0) {
    var wins = ObjC.castRefToObject(ref[0]);
    out.ax_windows = [];
    for (var i = 0; i < wins.count; i++) {
      var w = wins.objectAtIndex(i), r = Ref();
      $.AXUIElementCopyAttributeValue(w, $('AXTitle'), r);
      out.ax_windows.push({title: ObjC.unwrap(ObjC.castRefToObject(r[0]))});
    }
  }
  return JSON.stringify(out, null, 1);
}
