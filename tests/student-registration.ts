import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
// import { StudentRegistration } from "../target/types/student_registration";

describe("student-registration", () => {
  const provider = anchor.AnchorProvider.local();
anchor.setProvider(provider);
const student = anchor.web3.Keypair.generate();

  // const program = anchor.workspace.studentRegistration as Program<StudentRegistration>;
const program = anchor.workspace.studentRegistration;
it("creates a student account", async () => {
  await program.methods
    .createStudent("Dev", 1)
    .accounts({
      student: student.publicKey,
      signer: provider.wallet.publicKey,
    })
    .signers([student])
    .rpc();

  // fetch on-chain data
  const data = await program.account.student.fetch(student.publicKey);

  console.log("Stored student:", data);
});
});
