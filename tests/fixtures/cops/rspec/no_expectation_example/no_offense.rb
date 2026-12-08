it do
  expect(a?).to be(true)
end

it { is_expected.to be_failure }

it { is_expected.not_to be_nil }
it 'uses helper' do
  expect_replacement
end

def expect_replacement
  expect(true).to be true
end
