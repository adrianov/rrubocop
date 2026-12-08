describe Bacon do
  let(:bacon) { Bacon.new }
  it 'is chunky' do
    expect(bacon).to be_truthy
  end
end

describe 'pending later' do
  pending 'will add tests later'
end

describe 'includes' do
  it_behaves_like 'an animal'
end

# examples defined via iterator — not empty
context 'statuses' do
  {
    1 => 'A',
    2 => 'B'
  }.each_value do |status|
    it "handles #{status}" do
      expect(status).to be_present
    end
  end
end
