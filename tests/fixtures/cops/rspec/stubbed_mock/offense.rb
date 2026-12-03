RSpec.describe Foo do
  it 'x' do
    expect(foo).to receive(:bar).and_return(1)
    ^^^^^^^^^^^ RSpec/StubbedMock: Prefer `allow` over `expect` when configuring a response.
  end
  let(:foo) { double }
end
