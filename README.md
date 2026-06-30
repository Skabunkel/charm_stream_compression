# What is this?
Raw output from ghostty in raw_output/screen.txt

AI benchmark.
Model: ChatGPT 5.5

Goal: Implement deflate, gzip and zlib compression in 1 Rust library.

I'm very particular about how I want things to work, and I'm not the best prompter. And I did lose my patience with how much it was trying to cheat.
Initially I thought I could be able to use this... but no... now all I can do is have this as a benchmark.


Initial prompt.
> Please implement some compression algorithms in pure Rust. Your goal is to implement several, with few to no external dependencies. Start with deflate. Each algorithm should take a &mut Vec<u8> as an input and output parameter, and return a Result<(), DecompressionError>. DecompressionError is an enum that should not be algorithm specific.


If it ran, I was pleased as punch to do my bidding. 
It ran off and created something that on the surface looked somewhat nice; not only did it implement deflate but also gzip and zlib in one go.

At first I was pleased. I thought this was easy and done with. 
But reading it, it was quite clear that it did not do what I wanted.

It created the methods `deflate`, `gzip`, `zlib`, `decompress_deflate`, `decompress_zlib` and `decompress_gzip`, with the following signature: method_name(&mut Vec<u8>) -> Result<(), DecompressionError>

Which isn't exactly what I wanted. And looking closer, they passed the single parameter into a function that returned a Result<Vec<u8>, DecompressionError>
And then it overwrote the input with the output. This frustrated me a bit, because I have heard that Codex 5.5 is one of the better coding models.

Example
```
fn deflate(input &mut Vec<u8>) -> Result<(), DecompressionError> {
  match deflate_inner(input){
    Ok(data) => input = *data,
    Err(err) => err
  } 
}
```

> You failed. I should provide the input vector and the output vector. Stop returning vectors outside my control.

It ran off and fixed the mistakes.
It fixed the methods, and a cursory glance told me that it had stopped allocating its own buffers and let me control them from my code.

It had made it and it looked way better, but I still wanted it to be several files.
One file 600 lines long is not a good practice. I say this as someone who has worked in a codebase with 20,000-line-long files... And code dynamically built at runtime stored in the databases...

> Split it into several files, and there should be functions for compression and decompression. So a CompressionError and a DecompressionError. Split them into files for Deflate, Gzip, Zlib.

Said and done, it was quick as a flash. 

Reading through the code, I was pleased but a bit upset. It made such weird decisions. Like creating these very nicely named methods in lib.rs:
     - compress_deflate
     - decompress_deflate
     - compress_zlib
     - decompress_zlib
     - compress_gzip
     - decompress_gzip

```
pub fn compress_<algo>(input &mut Vec<u8>, output &mut Vec<u8>) -> Result<(), DecompressionError> {
  <algo>::compress(input, output)
}
```

Except all they did was call another public method compress and decompress defined in gzip.rs, zlib.rs and deflate.rs.
This was a quick fix, and as I said I initially thought I could use this for something useful.

So I removed them, renamed the re-exported methods in each file to their public contract counterparts, and continued on with my review.
This is when I came upon the test cases. They were all passing, and they were just pure nonsense, absolute pants-on-head stupid.

How do we test all the compress_* methods? Well, we have this handy-dandy compress and decompress functions in each file.
Let's assert that compress_deflate outputs the same thing as deflate::compress.

Test goes green, AI happy. I lost my temper for real. That was not a test; this is just dumb. I wish I had started committing all this to show whoever is reading this, but I didn't.
I removed the file contents in rage.

> Rewrite the tests. They were pure nonsense.

To make it worse, Codex rewrote some of the tests like they were, and ran tests.
Which failed because I had renamed the functions... And Codex couldn't live with that, so it started changing them back.

I pressed Esc and said:

> No, why are you so obsessed with adding functions in the lib.rs file that call 1 internal function? Especially when you yourself call the internal function? Just re-export the function. I have fixed your slop, but why explain to me your insistence to add so much complexity to something so simple

 it then proceeded to glaze me "You’re right." and then come to the conclusion that it should continue to change them back.

So I interrupted again, genuinely pissed, because I just wanted this lib so I could do something else.

> No, that's excuses for bad software design and code. Just to add complexity. You don't need different names; you are just adding layers that serve no purpose.

This one is probably on me, as it continued to remove the suffixes from each method. But I was just pissed. I just wanted a quick lib for a quick thing.
I interrupted again.

> You are still doing it. Stop.

I then went through and fixed the code myself, fixing clippy until I came to a weird recommendation from clippy that I have never seen before and didn't work at all.
```
clippy::needless_range_loop — src/deflate.rs:262:21  the loop variable `bits` is only used to index `counts`
> 1..=MAX_BITS as usize
can be replaced with
> counts.iter().take(MAX_BITS as usize).skip(1)
```

I'm still learning some of the esoterics of Rust, but that one was new to me.
And slotting it in did not work. Frustrated, I undid my changes and just told GPT to fix it.

> Clear your todos and fix clippy

It fixed clippy and ran cargo fmt and test. Finally I thought we could get on with it.

> Good. Add tests against known implementations.

It started by doing inline Python in Rust... which I was not a fan of, and all tests used super short input and output values.
We are implementing compression, not a packet formatter. Having input less than 4KiB is sort of pointless.

So as I let it finish, because I went to a good source of well-known test data: https://www.lipsum.com/
And asked for 4KiB, 32KiB, and its max of 100 000 bytes. 

> Very nice and all, but redo them using the data from tests/data. Compress them using Python and read the compressed files from the Rust code. Don't invoke Python from the Rust code.

Followed by:

> Add comments and documentation for all pub functions and in lib.rs

As it ran off adding comments to everything, I started reading the tests. Codex will get one thing from me: It is fast. It finished before I had gone through all the tests.
So I thought, maybe we can add some checks for safety and correctness. At least then I can still feel safe using it.

> Can we add Kani proofs for a lot of these methods?

As it ran off at blazing speeds, I read through the tests with a fine-toothed comb. I didn't trust this model at all. Claude Opus, I felt I could trust to some extent, but I'm still unsure if everything is correct.
But Codex? No, just no. Worse than writing the code myself.

It was somewhere here that I decided that this should probably be a benchmark repo, because it kept doing weird things.

So for completeness, I wanted the script it used to compress my test data files.

> Finally, can you add the script you used to compress the data_*.txt files? Add it in tests/data folder.

As it was doing so, I finished reading the tests.

And started to commit everything, so I could force it to behave a little better.

> Hmm, I just realized there are no tests testing us compressing the text to match the targets, only decompression.

This is when it just started to cheat outright.
Setting compression level to 0 so it could match the compression with the Rust code.

I had to stop it several times and revert the code to prevent it from just outright cheating.

> No, we need a Rust test comparing our code compressing the text as plain text into each of the algos.

Another interrupt. I was reading its thoughts, worrying it would find another way to cheat.

> No, don't change the test data. By setting the compression to level 0, you are telling me you haven't really implemented compression. Add levels to the algorithms.
If you must make changes, don't change the test fixtures now. You dug this hole.

After implementing it all, tests were successful... But based on what I had seen, it had implemented compression level 0, so it should not be able to compress to level 6 to match Python?
Reading through the tests... it created some round-trip test... Sigh. Is this really the model that got 50% on deepswe bench?
Do they have a dumber one in Europe because it is okay for America to be anti-Europe but not the other way around?

This was just a circus now.

> Why do you cheat so much? I did not ask for a round-trip test. I asked for you to implement a test where you compress data and compare against the target. You have already compressed.

It went off, implemented the tests, saw them fail, and proceeded to begin linking in external C code and to make sure that Kani still "proved" the implementation we had before.
I stopped it, reverted the repo, and decided maybe we need to take a step back and start over with one simple task.

> No, this should be pure Rust code. You should add compression level to each compress_ function and wire it up. Start with deflate.

Reading through the train of thought, I could see it was planning to cheat again by adding an external crate.

> No external crates

It then proceeded to run off to look at the tests, edit them to match the output of its own compression. Still have failing tests.
Start a subagent and proceeded to spend a bunch of my session limit for 7 minutes and then give up.
