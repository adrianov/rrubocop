# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.add_development_dependency "bundler"
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Gemspec/DevelopmentDependencies: Specify development dependencies in Gemfile.
  spec.add_development_dependency 'rspec', '~> 3.0'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Gemspec/DevelopmentDependencies: Specify development dependencies in Gemfile.
end
