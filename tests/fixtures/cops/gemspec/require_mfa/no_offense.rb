# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.metadata['rubygems_mfa_required'] = 'true'
end

Gem::Specification.new do |spec|
  spec.metadata = {
    'rubygems_mfa_required' => 'true'
  }
end

Gem::Specification.new do |spec|
  spec.metadata = {
    'homepage_uri' => 'https://example.com',
    'rubygems_mfa_required' => 'true'
  }
end
