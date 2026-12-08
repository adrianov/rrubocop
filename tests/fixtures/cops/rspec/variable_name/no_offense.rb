RSpec.describe Foo do
  let(:user_name) { 1 }
  let(:http_success?) { true }
end

module Helper
  def with_header
    let(:'X-Forwarded-For') { value }
  end
end
