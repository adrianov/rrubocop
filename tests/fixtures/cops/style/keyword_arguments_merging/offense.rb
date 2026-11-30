foo(x, **options.merge(y: 1))
         ^^^^^^^^^^^^^^^^^^^ Style/KeywordArgumentsMerging: Provide additional arguments directly rather than using `merge`.
foo(**opts.merge(other_options))
      ^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/KeywordArgumentsMerging: Provide additional arguments directly rather than using `merge`.
class_name.to_s.constantize.new(**init_params.merge(force: true)).call
                                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ Style/KeywordArgumentsMerging: Provide additional arguments directly rather than using `merge`.
