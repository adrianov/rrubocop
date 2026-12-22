it { is_expected.to have_http_status :unprocessable_entity }
                                     ^^^^^^^^^^^^^^^^^^^^^ RSpecRails/HttpStatusNameConsistency: Use `Prefer `:unprocessable_content` over `:unprocessable_entity`.

it { is_expected.to have_http_status :payload_too_large }
                                     ^^^^^^^^^^^^^^^^^^ RSpecRails/HttpStatusNameConsistency: Use `Prefer `:content_too_large` over `:payload_too_large`.
