RSpec.describe Foo do
  it 'x' do
    allow(foo).to receive(:bar) { |&blk| blk.call(1) }
                                ^^^^^^^^^^^^^^^^^^^^^ RSpec/Yield: Use `.and_yield`.
  end
  let(:foo) { double }
end
