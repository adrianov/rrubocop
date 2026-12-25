# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.add_runtime_dependency 'rubocop'
       ^^^^^^^^^^^^^^^^^^^^ Gemspec/AddRuntimeDependency: Use `add_dependency` instead of `add_runtime_dependency`.
  spec.add_runtime_dependency('rake', '~> 13.0')
       ^^^^^^^^^^^^^^^^^^^^ Gemspec/AddRuntimeDependency: Use `add_dependency` instead of `add_runtime_dependency`.
  spec.add_dependency 'rspec'
end
