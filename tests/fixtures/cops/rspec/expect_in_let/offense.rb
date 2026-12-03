let(:foo) do
  expect(something).to eq('foo')
  ^^^^^^ RSpec/ExpectInLet: Do not use `expect` in let
end