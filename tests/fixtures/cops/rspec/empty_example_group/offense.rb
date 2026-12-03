describe Bacon do
  let(:bacon) { Bacon.new }
  context 'extra chunky' do
  ^^^^^^^ RSpec/EmptyExampleGroup: Empty example group detected.
    let(:chunkiness) { true }
  end
  it 'is chunky' do
    expect(bacon).to be_truthy
  end
end
