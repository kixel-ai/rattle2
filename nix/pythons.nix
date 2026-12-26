# Python versions used by the generated bindings and their type checks.
{ pkgs }:
pkgs.linkFarm "pythons" {
  oldest = pkgs.python311;
  newest = pkgs.python315;
  free-threaded = pkgs.python315FreeThreading;
  typed = pkgs.python3.withPackages (it: [ it.mypy ]);
}
