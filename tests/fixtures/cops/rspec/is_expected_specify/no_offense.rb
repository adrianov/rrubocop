it { is_expected.to be_truthy }

specify { expect(1).to eq(1) }

specify do
  expect(1).to eq(1)
end