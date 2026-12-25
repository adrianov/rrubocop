# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.add_dependency 'rubocop'
  spec.add_dependency('rake', '~> 13.0')
  add_runtime_dependency
  spec.runtime_dependency 'x'
end
