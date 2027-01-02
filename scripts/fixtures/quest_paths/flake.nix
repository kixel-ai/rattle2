{
  outputs = { self }: {
    packages.deno = "deno";
    packages.pythons = import ./nix/pythons.nix;
    devShells.x86_64-linux = import ./nix/shells/default.nix;
  };
}
