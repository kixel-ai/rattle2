# read-brew.rb FORMULA
#
# Prints the platform, URL and hash of each archive in a formula, with just the part of Homebrew's language that ours uses.
class Formula
  @os = @cpu = nil
  class << self
    def desc(*) = nil
    def homepage(*) = nil
    def license(*) = nil
    def depends_on(*) = nil
    def test = nil
    def version(value = nil) = value ? @version = value : @version

    def on_macos(&) = on(:@os, "darwin", &)
    def on_linux(&) = on(:@os, "linux", &)
    def on_arm(&) = on(:@cpu, "aarch64", &)
    def on_intel(&) = on(:@cpu, "x86_64", &)
    def url(value) = @url = value
    def sha256(value) = puts("#{@cpu}-#{@os} #{@url} #{value}")

    private

    def on(name, value)
      instance_variable_set(name, value)
      yield
    end
  end
end

load File.expand_path(ARGV.fetch(0))
