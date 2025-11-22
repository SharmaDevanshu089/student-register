import * as anchor from "@coral-xyz/anchor";

describe("student-registration", () => {
  const provider = anchor.AnchorProvider.local();
  anchor.setProvider(provider);

  const program = anchor.workspace.student_registration;
  const student = anchor.web3.Keypair.generate();

  it("creates a student account", async () => {
    await program.methods
      .createStudent("Dev", 1)
      .accounts({
        student: student.publicKey,
        signer: provider.wallet.publicKey,
      })
      .signers([student])
      .rpc();

    const data = await program.account.student.fetch(student.publicKey);
    console.log("Student after creation:", data);
  });
it("computes average", async () => {
  await program.methods
    .computeAverage()
    .accounts({
      student: student.publicKey,
      signer: provider.wallet.publicKey,
    })
    .rpc();

  const data = await program.account.student.fetch(student.publicKey);
  console.log("Average:", data.average);
});

  it("adds marks", async () => {
    await program.methods
      .addMark(0, 90)
      .accounts({
        student: student.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    await program.methods
      .addMark(1, 80)
      .accounts({
        student: student.publicKey,
        signer: provider.wallet.publicKey,
      })
      .rpc();

    const data = await program.account.student.fetch(student.publicKey);
    console.log("Student after adding marks:", data);
  });
});
