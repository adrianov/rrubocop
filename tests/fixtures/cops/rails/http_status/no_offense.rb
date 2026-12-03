render :foo, status: :ok
redirect_to root_url, status: :moved_permanently
head :ok
assert_response :ok
