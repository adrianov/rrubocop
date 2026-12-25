# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.required_ruby_version = '>= 2.7'
  spec.required_ruby_version = '>= 2.7.0'
  spec.required_ruby_version = ['>= 2.7.0', '< 3.0.0']
  spec.required_ruby_version = Gem::Requirement.new('>= 2.7')
  spec.required_ruby_version = RUBY_VERSION
  spec.required_ruby_version = min_ruby
  spec.name = 'example'
end
