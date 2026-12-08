describe Foo do
  it 'a' do
    expect(x).to eq(1)
  end

  it 'b' do
    expect(x).to eq(2)
  end

  # same body in different contexts is OK
  context 'one' do
    it { is_expected.to be_failure }
  end

  context 'two' do
    it { is_expected.to be_failure }
  end
end