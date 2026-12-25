# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.add_dependency 'rubocop'
  spec.add_development_dependency
  spec.add_development_dependency 42
  spec.name = 'example'
end
