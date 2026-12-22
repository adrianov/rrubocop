assert_equal(a, b)
^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to eq(a)`.

assert_equal a, b
^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to eq(a)`.

assert_equal a, b, "must be equal"
^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to(eq(a), "must be equal")`.

assert_not_equal a, b
^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).not_to eq(a)`.

refute_equal a, b
^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).not_to eq(a)`.

assert_kind_of a, b
^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to be_a_kind_of(a)`.

assert_instance_of a, b
^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to be_an_instance_of(a)`.

assert_includes a, b
^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to include(b)`.

assert_in_delta a, b
^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to be_within(0.001).of(a)`.

assert_in_delta a, b, 1
^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to be_within(1).of(a)`.

assert_match /xyz/, b
^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(b).to match(/xyz/)`.

assert_nil a
^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to eq(nil)`.

assert_empty a
^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to be_empty`.

assert_true a
^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to be(true)`.

assert_false a
^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to be(false)`.

assert_predicate a, :valid?
^^^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(a).to be_valid`.

assert_response :redirect
^^^^^^^^^^^^^^^^^^^^^^^^^ RSpecRails/MinitestAssertions: Use `expect(response).to have_http_status(:redirect)`.
