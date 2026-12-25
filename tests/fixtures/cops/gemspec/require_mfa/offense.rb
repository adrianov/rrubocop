# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Gemspec/RequireMFA: `metadata['rubygems_mfa_required']` must be set to `'true'`.
  spec.name = 'example'
end

Gem::Specification.new do |spec|
  spec.metadata = {
    'rubygems_mfa_required' => 'false'
                               ^^^^^^^ Gemspec/RequireMFA: `metadata['rubygems_mfa_required']` must be set to `'true'`.
  }
end

Gem::Specification.new do |spec|
  spec.metadata['rubygems_mfa_required'] = 'false'
                                           ^^^^^^^ Gemspec/RequireMFA: `metadata['rubygems_mfa_required']` must be set to `'true'`.
end
