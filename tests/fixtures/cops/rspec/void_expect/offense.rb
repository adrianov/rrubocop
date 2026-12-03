RSpec.describe Foo do
  it 'x' do
    expect(1)
    ^^^^^^ RSpec/VoidExpect: Do not use `expect()` without `.to` or `.not_to`. Chain the methods or remove it.
  end
end
