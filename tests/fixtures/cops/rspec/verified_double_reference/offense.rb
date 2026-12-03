RSpec.describe Foo do
  it 'x' do
    instance_double('User')
                    ^^^^^^ RSpec/VerifiedDoubleReference: Use a constant class reference for verified doubles. String references are not verifying unless the class is loaded.
  end
end
