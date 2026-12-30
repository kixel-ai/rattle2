# CPython without a GIL, with ThreadSanitizer in all of its own code, which shows how it orders what threads do with one object.
{ pkgs }:
(pkgs.python315FreeThreading.override {
  # Nobody measures this one.
  enableOptimizations = false;
  enableLTO = false;
}).overrideAttrs
  (it: {
    configureFlags = it.configureFlags ++ [ "--with-thread-sanitizer" ];
  })
