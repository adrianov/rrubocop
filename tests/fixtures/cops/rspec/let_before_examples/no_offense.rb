describe Foo do
  let(:foo) { bar }

  it 'uses foo' do
    expect(foo).to be
  end
end

# include_context is not an example boundary for LetBeforeExamples.
RSpec.describe Bar do
  include_context 'shared setup'

  let(:enabled_setting) { :active_job_enabled? }

  it_behaves_like 'shared behaviour'
end
