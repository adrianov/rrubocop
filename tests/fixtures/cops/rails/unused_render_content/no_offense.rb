render json: {}, status: 200
render json: {}, status: :ok
head :no_content
render plain: 'ok', status: 500
render 'foo', status: :unprocessable_entity
render json: {}
