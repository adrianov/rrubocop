describe Foo do
  it 'a' do
    expect(x).to eq(1)
  end

  it 'b' do
  ^^^^^ RSpec/RepeatedExample: Don't repeat examples within an example group. Repeated on line(s) 2.
    expect(x).to eq(1)
  end
end