# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.required_ruby_version = '>= 2.4.0'
                               ^^^^^^^^^^^ Gemspec/RequiredRubyVersion: `required_ruby_version` and `TargetRubyVersion` (2.7, which may be specified in .rubocop.yml) should be equal.
end
