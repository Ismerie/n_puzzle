NAME		= n-puzzle

CRATE		= src
CARGO_BIN	= target/release/$(CRATE)

SRCS		= $(shell find src -name '*.rs') Cargo.toml

all: $(NAME)

$(NAME): $(SRCS)
	cargo build --release
	rm -f $(NAME)
	cp $(CARGO_BIN) $(NAME)

clean:
	cargo clean

fclean: clean
	rm -f $(NAME)

re: fclean all

.PHONY: all clean fclean re
