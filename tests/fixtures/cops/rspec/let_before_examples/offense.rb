describe Foo do
  it 'uses foo' do
    expect(foo).to be
  end

  let(:foo) { bar }
  ^^^ RSpec/LetBeforeExamples: Move `let` before the examples in the group.
end