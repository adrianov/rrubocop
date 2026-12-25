# rrubocop-filename: example.gemspec
Gem::Specification.new do |spec|
  spec.metadata = { 'key' => 'value' }
  spec.metadata['another-key'] = 'another-value'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Gemspec/AttributeAssignment: Use consistent style for Gemspec attributes assignment.
  spec.authors = %w[author-0 author-1]
  spec.authors[2] = 'author-2'
  ^^^^^^^^^^^^^^^^^^^^^^^^^^^ Gemspec/AttributeAssignment: Use consistent style for Gemspec attributes assignment.
end
