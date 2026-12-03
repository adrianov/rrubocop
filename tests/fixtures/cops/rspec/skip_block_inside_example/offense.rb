RSpec.describe Foo do
  it 'x' do
    skip 'reason' do
    ^^^^ RSpec/SkipBlockInsideExample: Don't pass a block to `skip` inside examples.
      work
    end
  end
end
