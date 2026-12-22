expect(b).to eq(a)
expect(b).not_to eq(a)
expect(b).to be_a_kind_of(a)
expect(a).to include(b)
expect(b).to be_within(1).of(a)
expect(b).to match(/xyz/)
expect(a).to eq(nil)
expect(a).to be_empty
expect(a).to be_valid
expect(response).to have_http_status(:success)
assert_predicate foo, :do_something
foo.assert_equal(a, b)
assert_nil()
assert_empty()
assert_true()
assert_response()
