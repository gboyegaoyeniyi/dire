# Doom Fire

This is an implementation of the fire effect from the classic 1993 doom game - I beleive should be 1993.

### How to Implement
While this is certainly a cool effect, and I would love to explain it to anyone. Its just not so easy for me to write a full guide.
So figure it out yourself, by reading the same guide I read here -> https://fabiensanglard.net/doom_fire_psx/

And just read the code its intuitive I believe.

The entire fire display, is a grid. The bottom row is set to white from the Fire Spectrum. Which grows from hotest to coolest, as in White towards black.
At eery time step, you transverse from top of the grid. Row by Row.

For each row, you check the pixels of the row below, randomly substract from the pixel value and randomy change the pistion it will be set to at the top row. And you get yourself the fire effect. 

![Dire](./dire_fire.gif)


### How to run this code

1. Simply clone the repo
2. Have the complete rust toolchain installed
3. And run the magic command
```rust
cargo run
```
Thats all




### Connect with me

If for some reason, you want to talk to me or have a chat with me.
Well, you could check my github profile for any communication channel I have available. 
https://github.com/gboyegaoyeniyi

