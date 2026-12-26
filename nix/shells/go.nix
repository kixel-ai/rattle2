{ pkgs }:
{
  # What `snek ffi --lang go` writes is tested in this shell.
  go = pkgs.mkShell { packages = [ pkgs.go ]; };
  devShells.swift = pkgs.mkShell { packages = [ pkgs.swift ]; };
}
