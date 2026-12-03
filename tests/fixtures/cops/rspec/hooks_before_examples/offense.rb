RSpec.describe Foo do
  it 'checks what foo does' do
    expect(foo).to be
  end

  before { prepare }
  ^^^^^^ RSpec/HooksBeforeExamples: Move `before` above the examples in the group.
end